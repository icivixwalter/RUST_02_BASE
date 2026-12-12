[package]
name = "@CRATE@"
description = "@NOME@"
version.workspace = true
edition.workspace = true
license.workspace = true
publish.workspace = true

[package.metadata.msys]
livello = "@LIV@"
codice = "@COD@"

[lints]
workspace = true

[dependencies]
base_err = { path = "@BASEPATH@02_BASE/base_err" }
