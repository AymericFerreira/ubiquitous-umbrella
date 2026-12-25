# Copies the Rust sources to src/rust.
# R CMD build cannot see the files outside this folder.
# Run it in this folder, before R CMD build: Rscript bootstrap.R

root <- file.path("..", "..")
rust <- file.path("src", "rust")
unlink(rust, recursive = TRUE)

files <- c(
  "crates/c/Cargo.toml", "crates/c/include", "crates/c/src",
  "crates/core/Cargo.toml", "crates/core/src",
  "crates/core/LICENSE-APACHE", "crates/core/LICENSE-MIT",
  "Cargo.lock"
)
for (file in files) {
  target <- file.path(rust, dirname(file))
  dir.create(target, recursive = TRUE, showWarnings = FALSE)
  stopifnot(file.copy(file.path(root, file), target, recursive = TRUE))
}

# The copy has only two of the crates.
manifest <- readLines(file.path(root, "Cargo.toml"))
members <- grepl("^members = \\[.*\\]$", manifest)
stopifnot(sum(members) == 1)
manifest[members] <- 'members = ["crates/c", "crates/core"]'
writeLines(manifest, file.path(rust, "Cargo.toml"))

# Removes the other crates from Cargo.lock too. The versions stay the same.
manifest_path <- file.path(rust, "Cargo.toml")
status <- system2("cargo", c("update", "--quiet", "--workspace", "--manifest-path", manifest_path))
stopifnot(status == 0)
