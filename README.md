# notify

A simple CLI tool to display Windows toast notifications.

## Requirements

- Windows 10 or later

## Build

```
cargo build --release
```

## Usage

```
notify -m "Hello, World!"
notify -t "Title" -m "Message body"
```

### Options

| Option | Description | Default |
|---|---|---|
| `-t`, `--title` | Notification title | `notify` |
| `-m`, `--message` | Notification message (required) | |
