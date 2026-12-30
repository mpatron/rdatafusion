---
name: rust-development
description: >
  Développer, corriger, refactoriser et tester du code Rust.
  Utiliser ce skill lors de toute modification de fichiers Rust,
  Cargo.toml ou de tests Rust. Appliquer les bonnes pratiques
  Rust concernant ownership, borrowing, gestion des erreurs,
  programmation asynchrone, performances et sécurité mémoire.
  Prendre en compte Apache DataFusion lorsque le projet
  utilise cette bibliothèque.
---

# Rust Development

## 1. Objectif

Produire du code Rust :

- Idiomatique et maintenable.
- Performant sans optimisation prématurée.
- Sécurisé et robuste.
- Compatible avec l'architecture existante.
- Accompagné de tests pertinents.
- Conforme aux recommandations de Clippy.

Privilégier les solutions simples et explicites.

## 2. Analyse du projet

Avant toute modification :

1. Examiner `Cargo.toml`.
2. Identifier la version et l'édition Rust.
3. Identifier les dépendances existantes.
4. Examiner l'organisation des modules.
5. Rechercher les implémentations similaires.
6. Identifier les tests existants.

Ne pas ajouter de dépendances sans justification.

Respecter les versions des bibliothèques utilisées.

## 3. Conventions de développement

### Nommage

Respecter les conventions Rust :

- `snake_case` : fonctions, variables et modules.
- `PascalCase` : structures, enums et traits.
- `SCREAMING_SNAKE_CASE` : constantes.

### Organisation

- Favoriser les fonctions courtes.
- Limiter les responsabilités de chaque module.
- Éviter la duplication.
- Utiliser les traits pour les abstractions pertinentes.
- Préférer les types explicites aux valeurs magiques.

Ne pas introduire d'abstraction inutile.

## 4. Ownership et borrowing

Privilégier les références lorsque la propriété
des données n'est pas nécessaire.

Exemple :

```rust
fn count_characters(value: &str) -> usize {
    value.chars().count()
}
```

Règles :

- Éviter les appels inutiles à `clone()`.
- Préférer `&str` à `&String` pour les paramètres.
- Préférer `&[T]` à `&Vec<T>`.
- Utiliser `Arc<T>` uniquement lorsque
  le partage de propriété est nécessaire.
- Utiliser `Mutex` ou `RwLock` uniquement
  lorsque la synchronisation est nécessaire.

Ne jamais utiliser `unsafe` sans justification
technique explicite.

## 5. Gestion des erreurs

Utiliser `Result<T, E>` pour les opérations
susceptibles d'échouer.

Ne pas utiliser `unwrap()` ou `expect()`
dans le code de production, sauf pour un invariant
documenté et justifié.

Préférer la propagation des erreurs avec `?`.

Exemple :

```rust
use std::fs;
use std::io;

fn read_config(path: &str) -> Result<String, io::Error> {
    let content = fs::read_to_string(path)?;
    Ok(content)
}
```

Utiliser :

- `thiserror` pour les erreurs métier typées.
- `anyhow` pour la propagation d'erreurs
  dans les applications, si cette dépendance est déjà disponible.

Ne pas ajouter ces dépendances automatiquement.

## 6. Programmation asynchrone

Lorsque le projet utilise Tokio :

- Respecter le runtime existant.
- Éviter les opérations bloquantes dans les tâches async.
- Utiliser `tokio::task::spawn_blocking`
  lorsque cela est approprié.
- Éviter les mutex synchrones conservés
  pendant un `.await`.
- Gérer explicitement les erreurs des tâches.
- Éviter de créer des runtimes imbriqués.

Ne pas transformer une fonction synchrone
en fonction asynchrone sans nécessité.

## 7. Apache DataFusion

Lorsque le projet utilise Apache DataFusion :

- Respecter la version définie dans `Cargo.toml`.
- Réutiliser les API existantes du projet.
- Éviter les conversions inutiles de `RecordBatch`.
- Privilégier les opérations vectorisées.
- Limiter les allocations intermédiaires.
- Respecter les types Apache Arrow.
- Éviter les copies de données inutiles.

Pour les extensions DataFusion :

- Respecter les interfaces de la version installée.
- Documenter les hypothèses de performance.
- Vérifier les types d'entrée et de sortie.
- Prévoir des tests sur les valeurs NULL.
- Tester les cas limites.

Ne jamais inventer une API DataFusion.

## 8. Performances

Ne pas optimiser sans raison mesurable.

Avant une optimisation :

1. Identifier le problème.
2. Définir une mesure de référence.
3. Identifier les allocations ou les traitements coûteux.
4. Proposer une modification ciblée.
5. Comparer les performances avant et après.

Privilégier les benchmarks reproductibles.

Utiliser Criterion si le projet le prévoit.

Ne pas affirmer qu'une modification améliore
les performances sans mesure.

## 9. Tests

Toute modification fonctionnelle doit être
accompagnée de tests adaptés.

Prévoir :

- Des tests unitaires.
- Des tests d'intégration lorsque nécessaires.
- Des tests des erreurs.
- Des tests des cas limites.
- Des tests des entrées vides.
- Des tests des valeurs NULL lorsque pertinentes.

Exemple :

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_count_characters() {
        assert_eq!(count_characters("hello"), 5);
        assert_eq!(count_characters(""), 0);
        assert_eq!(count_characters("é"), 1);
    }
}
```

Ne pas supprimer un test pour faire passer une modification.

## 10. Validation

Après toute modification de code :

Exécuter, lorsque l'environnement le permet :

```bash
cargo fmt --all -- --check
cargo check --all-targets
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

Pour un workspace :

```bash
cargo test --workspace
```

Si une commande échoue :

1. Examiner le message d'erreur.
2. Identifier la cause.
3. Corriger le problème.
4. Relancer la validation concernée.

Ne jamais déclarer une validation réussie
si elle n'a pas été exécutée.

## 11. Documentation

Documenter les API publiques lorsque nécessaire.

Utiliser les commentaires Rustdoc :

```rust
/// Calcule le nombre de caractères Unicode.
///
/// # Arguments
///
/// * `value` - Chaîne à analyser.
///
/// # Returns
///
/// Nombre de caractères Unicode.
pub fn count_characters(value: &str) -> usize {
    value.chars().count()
}
```

Éviter les commentaires qui répètent simplement
le code.

## 12. Modification du code existant

Lorsqu'une modification est demandée :

1. Comprendre le comportement actuel.
2. Identifier les fichiers concernés.
3. Proposer une modification minimale.
4. Préserver les API publiques sauf demande contraire.
5. Adapter les tests.
6. Exécuter les validations disponibles.

Ne pas refactoriser des modules sans rapport
avec la demande.

## 13. Réponse attendue de Copilot

Après une modification, fournir :

### Modifications

- Les fichiers modifiés.
- Un résumé des changements.
- La justification des choix techniques.

### Validation

- Les commandes exécutées.
- Les résultats obtenus.
- Les tests non exécutés et leurs raisons.

### Points d'attention

- Les limitations éventuelles.
- Les impacts sur les performances.
- Les risques de compatibilité.

Rester concis et factuel.

## 14. Ressources complémentaires

Consulter si nécessaire :

- `references/architecture.md`
  pour comprendre l'architecture du projet.

- `references/coding-standards.md`
  pour les conventions supplémentaires.

Utiliser `scripts/check.sh`
pour exécuter les contrôles automatisés.
