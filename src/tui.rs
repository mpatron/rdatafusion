use std::{
    collections::VecDeque,
    io::{self, Stdout},
    time::Duration,
};

use anyhow::{Context, Result};
use crossterm::{
    event::{self, Event, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Gauge, Paragraph, Row, Table, Wrap},
};
use tokio::{sync::mpsc::UnboundedReceiver, task::JoinHandle};

use crate::datafusion::QueryResults;

pub enum ProgressEvent {
    Connecting,
    Connected,
    ExportStarted {
        total: usize,
    },
    TableStarted {
        schema: String,
        table: String,
    },
    TableCompleted {
        schema: String,
        table: String,
        rows: u64,
    },
    Querying,
}

#[derive(Default)]
struct App {
    phase: String,
    database: String,
    total_tables: usize,
    completed_tables: usize,
    current_table: Option<String>,
    logs: VecDeque<String>,
    results: Option<QueryResults>,
    error: Option<String>,
}

impl App {
    fn apply(&mut self, event: ProgressEvent) {
        match event {
            ProgressEvent::Connecting => {
                self.phase = "Connexion à PostgreSQL".to_owned();
                self.database = "Connexion en cours".to_owned();
            }
            ProgressEvent::Connected => {
                self.phase = "PostgreSQL connecté".to_owned();
                self.database = "Connecté".to_owned();
            }
            ProgressEvent::ExportStarted { total } => {
                self.phase = "Export des tables".to_owned();
                self.total_tables = total;
                self.completed_tables = 0;
                self.push_log(format!("{total} table(s) à exporter"));
            }
            ProgressEvent::TableStarted { schema, table } => {
                let name = format!("{schema}.{table}");
                self.phase = "Export des tables".to_owned();
                self.current_table = Some(name.clone());
                self.push_log(format!("Export de {name}"));
            }
            ProgressEvent::TableCompleted {
                schema,
                table,
                rows,
            } => {
                self.completed_tables += 1;
                self.current_table = None;
                self.push_log(format!("{}.{} terminé ({rows} lignes)", schema, table));
            }
            ProgressEvent::Querying => {
                self.phase = "Requête DataFusion".to_owned();
                self.push_log("Exécution de la requête DataFusion".to_owned());
            }
        }
    }

    fn push_log(&mut self, message: String) {
        const MAX_LOG_LINES: usize = 4;
        if self.logs.len() == MAX_LOG_LINES {
            self.logs.pop_front();
        }
        self.logs.push_back(message);
    }

    fn finish(&mut self, result: &Result<QueryResults>) {
        self.current_table = None;
        match result {
            Ok(results) => {
                self.phase = "Terminé".to_owned();
                self.results = Some(results.clone());
                self.push_log("Traitement terminé avec succès".to_owned());
            }
            Err(error) => {
                self.phase = "Échec".to_owned();
                self.error = Some(format!("{error:#}"));
                self.push_log("Le traitement a échoué".to_owned());
            }
        }
    }
}

struct Tui {
    terminal: Terminal<CrosstermBackend<Stdout>>,
    restored: bool,
}

impl Tui {
    fn new() -> Result<Self> {
        enable_raw_mode().context("could not enable terminal raw mode")?;
        let mut stdout = io::stdout();
        if let Err(error) = execute!(stdout, EnterAlternateScreen) {
            disable_raw_mode().context("could not restore raw mode after TUI setup failed")?;
            return Err(error).context("could not enter the alternate terminal screen");
        }

        let terminal = match Terminal::new(CrosstermBackend::new(stdout)) {
            Ok(terminal) => terminal,
            Err(error) => {
                execute!(io::stdout(), LeaveAlternateScreen)
                    .context("could not leave the alternate screen after TUI setup failed")?;
                disable_raw_mode().context("could not restore raw mode after TUI setup failed")?;
                return Err(error).context("could not initialize the TUI terminal");
            }
        };

        Ok(Self {
            terminal,
            restored: false,
        })
    }

    fn draw(&mut self, app: &App) -> Result<()> {
        self.terminal
            .draw(|frame| render(frame, app))
            .context("could not draw the TUI")?;
        Ok(())
    }

    fn restore(&mut self) -> Result<()> {
        if self.restored {
            return Ok(());
        }

        self.terminal
            .show_cursor()
            .context("could not restore the terminal cursor")?;
        execute!(self.terminal.backend_mut(), LeaveAlternateScreen)
            .context("could not leave the alternate terminal screen")?;
        disable_raw_mode().context("could not disable terminal raw mode")?;
        self.restored = true;
        Ok(())
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

pub async fn run(
    mut events: UnboundedReceiver<ProgressEvent>,
    task: JoinHandle<Result<QueryResults>>,
) -> Result<QueryResults> {
    let mut tui = Tui::new()?;
    let result = run_dashboard(&mut tui, &mut events, task).await;
    let restore_result = tui.restore();

    match (result, restore_result) {
        (Ok(results), Ok(())) => Ok(results),
        (Err(error), Ok(())) => Err(error),
        (Ok(_), Err(error)) => Err(error),
        (Err(error), Err(restore_error)) => Err(error.context(format!(
            "terminal restoration also failed: {restore_error:#}"
        ))),
    }
}

async fn run_dashboard(
    tui: &mut Tui,
    events: &mut UnboundedReceiver<ProgressEvent>,
    task: JoinHandle<Result<QueryResults>>,
) -> Result<QueryResults> {
    let mut app = App::default();
    let mut tick = tokio::time::interval(Duration::from_millis(100));
    let mut task = Box::pin(task);

    let result = loop {
        tokio::select! {
            result = &mut task => {
                break result
                    .context("pipeline task panicked")
                    .and_then(|result| result);
            }
            Some(event) = events.recv() => app.apply(event),
            _ = tick.tick() => tui.draw(&app)?,
        }
    };

    while let Ok(event) = events.try_recv() {
        app.apply(event);
    }
    app.finish(&result);
    tui.draw(&app)?;
    wait_for_key()?;
    result
}

fn wait_for_key() -> Result<()> {
    loop {
        if event::poll(Duration::from_millis(100)).context("could not poll terminal input")? {
            if matches!(
                event::read().context("could not read terminal input")?,
                Event::Key(key) if key.kind == KeyEventKind::Press
            ) {
                return Ok(());
            }
        }
    }
}

fn render(frame: &mut ratatui::Frame<'_>, app: &App) {
    let areas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(5),
            Constraint::Min(6),
            Constraint::Length(5),
            Constraint::Length(1),
        ])
        .split(frame.area());

    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            " RDataFusion ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("PostgreSQL  →  Parquet  →  DataFusion"),
    ]))
    .block(Block::default().borders(Borders::ALL));
    frame.render_widget(header, areas[0]);

    let status = Block::default().title(" État ").borders(Borders::ALL);
    let status_area = status.inner(areas[1]);
    frame.render_widget(status, areas[1]);
    let status_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .split(status_area);
    frame.render_widget(
        Paragraph::new(format!(
            "PostgreSQL : {}    Étape : {}",
            app.database, app.phase
        )),
        status_rows[0],
    );
    frame.render_widget(
        Paragraph::new(match &app.current_table {
            Some(table) => format!("En cours : {table}"),
            None => "En cours : —".to_owned(),
        }),
        status_rows[1],
    );
    let percent = if app.total_tables == 0 {
        0
    } else {
        ((app.completed_tables * 100) / app.total_tables).min(100) as u16
    };
    frame.render_widget(
        Gauge::default()
            .percent(percent)
            .label(format!(
                "{} / {} tables",
                app.completed_tables, app.total_tables
            ))
            .gauge_style(Style::default().fg(Color::Green)),
        status_rows[2],
    );

    let result_block = Block::default()
        .title(" Résultat DataFusion ")
        .borders(Borders::ALL);
    let result_area = result_block.inner(areas[2]);
    frame.render_widget(result_block, areas[2]);
    if let Some(error) = &app.error {
        frame.render_widget(
            Paragraph::new(error.as_str())
                .style(Style::default().fg(Color::Red))
                .wrap(Wrap { trim: true }),
            result_area,
        );
    } else if let Some(results) = &app.results {
        if results.headers.is_empty() {
            frame.render_widget(Paragraph::new("Aucun résultat."), result_area);
        } else {
            let widths = results
                .headers
                .iter()
                .map(|_| Constraint::Ratio(1, results.headers.len() as u32))
                .collect::<Vec<_>>();
            let header = Row::new(results.headers.iter().map(|header| {
                Cell::from(header.as_str()).style(
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                )
            }));
            let rows = results
                .rows
                .iter()
                .map(|row| Row::new(row.iter().map(|cell| Cell::from(cell.as_str()))));
            frame.render_widget(
                Table::new(rows, widths)
                    .header(header)
                    .block(Block::default().borders(Borders::NONE)),
                result_area,
            );
        }
    } else {
        frame.render_widget(
            Paragraph::new("Les résultats apparaîtront ici à la fin de la requête."),
            result_area,
        );
    }

    let logs = app.logs.iter().cloned().collect::<Vec<_>>().join("\n");
    frame.render_widget(
        Paragraph::new(logs)
            .block(Block::default().title(" Événements ").borders(Borders::ALL))
            .wrap(Wrap { trim: true }),
        areas[3],
    );

    let footer = if app.results.is_some() || app.error.is_some() {
        "Appuyez sur une touche pour quitter"
    } else {
        "Traitement en cours — actualisation automatique"
    };
    frame.render_widget(
        Paragraph::new(footer).style(Style::default().fg(Color::Yellow)),
        areas[4],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_table_export_progress() {
        let mut app = App::default();
        app.apply(ProgressEvent::ExportStarted { total: 2 });
        app.apply(ProgressEvent::TableStarted {
            schema: "public".to_owned(),
            table: "actor".to_owned(),
        });

        assert_eq!(app.current_table.as_deref(), Some("public.actor"));
        assert_eq!(app.completed_tables, 0);

        app.apply(ProgressEvent::TableCompleted {
            schema: "public".to_owned(),
            table: "actor".to_owned(),
            rows: 200,
        });

        assert_eq!(app.current_table, None);
        assert_eq!(app.completed_tables, 1);
    }
}
