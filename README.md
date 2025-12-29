# Rust Learning Journey

Mon espace d'apprentissage du langage Rust. Ce repository contient mes projets et exercices au fur et à mesure de ma progression.

## Projets

### 1. hello_rust

Premier projet d'apprentissage couvrant les **fondamentaux de Rust** :

| Concept | Description |
|---------|-------------|
| Variables | `let`, `mut`, types de données (i32, f64, bool, &str, String) |
| Conditions | `if`, `else if`, `else`, expressions conditionnelles |
| Boucles | `for`, `while`, `loop`, `break` |
| Fonctions | Paramètres, retours implicites/explicites |
| Collections | Arrays (taille fixe), Vectors (dynamiques) |
| Ownership | Move, Clone, Copy |
| Borrowing | Références immutables `&`, mutables `&mut` |

```bash
cd hello_rust && cargo run
```

---

### 2. calculator

Calculatrice CLI interactive avec gestion d'erreurs robuste.

**Fonctionnalités :**
- Opérations : `+`, `-`, `*`, `/`
- Support des nombres décimaux (f64)
- Protection division par zéro
- Gestion d'erreurs avec `match`
- Boucle pour calculs multiples

**Concepts appris :**
- `std::io` - lecture input utilisateur
- `.trim()` / `.parse()` - transformation des données
- Pattern matching avec `match`

```bash
cd calculator && cargo run
```

**Exemple d'utilisation :**
```
=== Enter your first number ====
10
=== Select your calculated * + - / ===
+
=== Enter your second number ====
5
result of 10+5= 15
```

---

## Structure du projet

```
RUST/
├── README.md
├── hello_rust/          # Fondamentaux Rust
│   ├── Cargo.toml
│   └── src/main.rs
└── calculator/          # Calculatrice CLI
    ├── Cargo.toml
    ├── README.md
    └── src/main.rs
```

## Prérequis

- [Rust](https://www.rust-lang.org/tools/install) (edition 2024)
- Cargo (inclus avec Rust)

## Auteur

Idir Guettab

## License

MIT
