# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Windows toast notification CLI tool written in Rust. Takes a message (and optional title) via command-line arguments and displays a Windows toast notification using the WinRT API.

## Build Commands

- **Build:** `cargo build`
- **Release build:** `cargo build --release`
- **Run:** `cargo run -- -m "message"` or `cargo run -- -t "title" -m "message"`
- **Check (no codegen):** `cargo check`
- **Test:** `cargo test`

## Build Configuration

- Static CRT linking is enabled for MSVC targets via `.cargo/config.toml`
- Release profile uses LTO, single codegen unit, and symbol stripping for minimal binary size

## Key Dependencies

- `clap` (derive API) — CLI argument parsing
- `tauri-winrt-notification` — Windows toast notification via WinRT

## Architecture

Single-binary CLI (`src/main.rs`). Uses PowerShell's AppUserModelID (`Toast::POWERSHELL_APP_ID`) for toast notifications since the app doesn't have its own registered AppUserModelID.

## Conventions

- Commit messages must be written in English.

## Platform

Windows-only. The `tauri-winrt-notification` crate requires Windows 10+.
