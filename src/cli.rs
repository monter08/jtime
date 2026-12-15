use crate::completion;
use clap::{Parser, Subcommand};
use clap_complete::engine::{ArgValueCandidates, ArgValueCompleter};

#[derive(Parser)]
#[command(
    name = "jtime",
    author = "Dawid Stachow",
    version = env!("CARGO_PKG_VERSION"),
    about = "Jira time tracking CLI tool"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// (Alias: l)
    /// Log time for a task
    /// Example: jtime log XX-1234 --day 2 --time 1h30m
    /// Default day is today
    /// Default time is 8h
    #[clap(alias = "l")]
    Log {
        /// Task identifier (eg. XX-1234)
        #[arg(add = ArgValueCandidates::new(completion::tasks))]
        task: Option<String>,

        /// Day in this monh (eg. 2 or multiple days 2-5)
        /// Default is current day
        /// Example: 2
        #[arg(add = ArgValueCompleter::new(completion::days))]
        day: Option<String>,

        /// Time spent (e.g. 1h30m)
        /// Default is 8h (asked interactively when the task is picked from the list)
        #[arg(add = ArgValueCandidates::new(completion::times))]
        time: Option<String>,

        /// Comment for worklog (e.g. retro)
        #[arg(add = ArgValueCandidates::new(completion::comments))]
        comment: Option<String>,

        /// Skip confirmation
        #[clap(long, default_value_t = false)]
        yes: bool,

        /// Task but can be provided as option
        #[arg(short = 'd', long = "day", value_name = "DAY", add = ArgValueCompleter::new(completion::days))]
        option_day: Option<String>,

        /// Task but can be provided as option
        #[arg(short = 't', long = "time", value_name = "TIME", add = ArgValueCandidates::new(completion::times))]
        option_time: Option<String>,

        /// Comment but can be provided as option
        #[arg(short = 'c', long = "comment", value_name = "COMMENT", add = ArgValueCandidates::new(completion::comments))]
        option_comment: Option<String>,
    },

    /// (Alias: m)
    /// List monthly time logs
    /// Get for Febuary: jtime m --month 2
    /// Example: jtime m --cache
    #[clap(alias = "m")]
    Month {
        /// Use cached data
        #[clap(long, default_value_t = false)]
        cache: bool,

        /// Month number (1-12)
        /// Default is current month
        /// Example: 2
        #[clap(short, long, add = ArgValueCandidates::new(completion::months))]
        month: Option<u32>,
    },

    /// (Alias: p)
    /// Peek at another user's monthly time logs
    /// Example: jtime peek jan.kowalski --month 2
    #[clap(alias = "p")]
    Peek {
        /// Jira username (eg. jan.kowalski)
        #[arg(add = ArgValueCompleter::new(completion::users))]
        user: String,

        /// Month number (1-12)
        /// Default is current month
        #[clap(short, long, add = ArgValueCandidates::new(completion::months))]
        month: Option<u32>,
    },

    /// (Alias: w)
    /// List weekly time logs
    /// Example: jtime week
    #[clap(alias = "w")]
    Week {
        /// Use cached data
        #[clap(long, short, default_value_t = false)]
        cache: bool,

        /// Previous week
        #[clap(long, short, default_value_t = false)]
        prev: bool,
    },

    /// (Alias: c)
    /// Show or set configuration
    /// Example: jtime config --url https://jira.com --token 123
    #[clap(alias = "c")]
    Config {
        /// Jira URL
        #[clap(long, add = ArgValueCandidates::new(completion::jira_urls))]
        url: Option<String>,

        /// Jira token
        #[clap(long)]
        token: Option<String>,

        /// Nager url
        #[clap(long, add = ArgValueCandidates::new(completion::nager_urls))]
        nager_url: Option<Option<String>>,

        /// Country code for nager
        #[clap(long, add = ArgValueCandidates::new(completion::country_codes))]
        nager_country_code: Option<Option<String>>,

        /// Show weekends
        #[clap(long)]
        show_weekends: Option<bool>,

        /// Work hours per day (default: 8.0)
        #[clap(long, add = ArgValueCandidates::new(completion::work_hours))]
        work_hours_per_day: Option<f32>,

        /// Show remaining time per day in calendar (default: true)
        #[clap(long)]
        show_remaining_per_day: Option<bool>,
    },

    /// (Alias: u)
    /// Update JTime to the latest version
    /// Example: jtime update
    #[clap(alias = "u")]
    Update,
}
