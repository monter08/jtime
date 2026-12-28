# JTime - Jira Time Tracking CLI Tool
[![Build and Test](https://github.com/monter08/jtime/actions/workflows/ci.yml/badge.svg)](https://github.com/monter08/jtime/actions/workflows/ci.yml)

A simple command-line tool to track and manage your time in Jira.

## Features

- Log time to Jira tasks
- View monthly time logs
- View weekly time logs

## Installation

### Easy Installation

```bash
curl -sSL https://raw.githubusercontent.com/monter08/jtime/main/install.sh | bash
```

### From source

```bash
# Build and install
cargo install --git https://github.com/monter08/jtime.git
```

## Usage

### Log time

Log time spent on a specific Jira task:

```bash
# Log 8 hours (default) for today
jtime log XX-1234

# Short version
jtime l XX-1234

# Log 1 hour and 30 minutes for the 2nd day of current month
jtime l XX-1234 2 1h30m

# Log time for multiple days
jtime l XX-1234 2-5 1h30m

# Skip confirmation prompt
jtime l XX-1234 -y
```

### View monthly logs

View time logs for the current or specified month:

```bash
# View current month
jtime month

# Short version
jtime m

# View February
jtime m --month 2
jtime m -m 2

# View December 2026, even after the year changes
jtime m -m 12 --year 2026

# Use cached data for the selected date range
jtime m --cache
jtime m -c
```

The month and year default to the current UTC month and year, as before. Use
`--year` (or `-y`) to select a different year. It also works with
`jtime peek USER -m 12 --year 2026`.

### View weekly logs

View time logs for the current week:

```bash
# View current week
jtime week

# Short version
jtime w

# Use cached data
jtime w --cache
jtime w -c

# View previous week
jtime w --prev
jtime w -p
```

### Shell completion

JTime ships dynamic completion for every command: task keys (assigned to you or
logged in the last weeks), days of the current month and ranges (`2-5`), times,
months, Jira users for `peek`, and config values (e.g. Nager country codes).

Enable it in your shell:

```bash
# zsh
echo "source <(COMPLETE=zsh jtime)" >> ~/.zshrc

# bash
echo "source <(COMPLETE=bash jtime)" >> ~/.bashrc

# fish
echo "COMPLETE=fish jtime | source" >> ~/.config/fish/completions/jtime.fish
```

Task suggestions are cached for 6 hours (in the system temp dir) so that
<kbd>Tab</kbd> stays fast.

### Add greeting (example in fish)
If you want to see what you're working on every time you open your terminal, add the following to your ~/.config/fish/config.fish:

```fish
function fish_greeting
  jtime w --cache
end
```

### Configuration

Set up or view your Jira configuration:

```bash
# View current configuration
jtime config

# Set Jira host (without https://)
jtime config --url jira.your-company.com

# Set Jira API token
jtime config --token your-api-token

# Configure weekend display
jtime config --show-weekends true

# Set work hours per day (used for remaining/overtime calculations)
jtime config --work-hours-per-day 7.5

# Toggle remaining time display per day in calendar
jtime config --show-remaining-per-day false
```

## Configuration

The configuration file is stored at `~/.config/jtime/config.json`.

Example configuration:

```json
{
  "jira_url": "jira.your-company.com",
  "jira_token": "your-jira-api-token",
  "show_weekends": false,
  "work_hours_per_day": 8.0,
  "show_remaining_per_day": true
}
```

### Config options

| Option | Type | Default | Description |
|---|---|---|---|
| `jira_url` | string | — | Jira host without `https://` (e.g. `jira.your-company.com`) |
| `jira_token` | string | — | Personal Access Token for Jira |
| `show_weekends` | bool | `false` | Show Saturday and Sunday in calendar |
| `work_hours_per_day` | number | `8.0` | Number of working hours per day used to calculate remaining/overtime |
| `show_remaining_per_day` | bool | `true` | Show `remaining: -Xh` lines in the calendar for days that are not fully logged |

## License

MIT
