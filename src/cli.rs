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
    /// Log time for a task (alias: l)
    ///
    /// Without a task you pick one from the tasks assigned to you.
    ///
    /// Examples:
    ///   jtime log XX-1234                 8h today
    ///   jtime log XX-1234 2 1h30m         1h30m on the 2nd of this month
    ///   jtime log XX-1234 2-5 4h          4h on each workday from the 2nd to the 5th
    ///   jtime log XX-1234 -d yesterday -y without confirmation
    #[command(alias = "l", verbatim_doc_comment)]
    Log {
        /// Task key, e.g. XX-1234 [default: pick from your tasks]
        #[arg(add = ArgValueCandidates::new(completion::tasks))]
        task: Option<String>,

        /// Day(s) of the current month: 2, 2-5, today, yesterday or DD-MM-YYYY [default: today]
        #[arg(add = ArgValueCompleter::new(completion::days))]
        day: Option<String>,

        /// Time spent, e.g. 1h30m [default: 8h]
        #[arg(add = ArgValueCandidates::new(completion::times))]
        time: Option<String>,

        /// Worklog comment, e.g. retro
        #[arg(add = ArgValueCandidates::new(completion::comments))]
        comment: Option<String>,

        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,

        /// Same as DAY, as an option
        #[arg(short = 'd', long = "day", value_name = "DAY", add = ArgValueCompleter::new(completion::days))]
        option_day: Option<String>,

        /// Same as TIME, as an option
        #[arg(short = 't', long = "time", value_name = "TIME", add = ArgValueCandidates::new(completion::times))]
        option_time: Option<String>,

        /// Same as COMMENT, as an option
        #[arg(short = 'c', long = "comment", value_name = "COMMENT", add = ArgValueCandidates::new(completion::comments))]
        option_comment: Option<String>,
    },

    /// Show your monthly time logs (alias: m)
    ///
    /// Examples:
    ///   jtime month              current month
    ///   jtime month -m 2         February
    ///   jtime month -m 12 --year 2026
    ///   jtime month --cache      use cached data
    #[command(alias = "m", verbatim_doc_comment)]
    Month {
        /// Use cached data
        #[arg(short, long)]
        cache: bool,

        /// Month number, 1-12 [default: current month]
        #[arg(short, long, add = ArgValueCandidates::new(completion::months))]
        month: Option<u32>,

        /// Calendar year [default: current year]
        #[arg(short, long)]
        year: Option<i32>,
    },

    /// Show another user's monthly time logs (alias: p)
    ///
    /// Examples:
    ///   jtime peek jan.kowalski
    ///   jtime peek jan.kowalski -m 2
    ///   jtime peek jan.kowalski -m 12 --year 2026
    #[command(alias = "p", verbatim_doc_comment)]
    Peek {
        /// Jira username, e.g. jan.kowalski
        #[arg(add = ArgValueCompleter::new(completion::users))]
        user: String,

        /// Month number, 1-12 [default: current month]
        #[arg(short, long, add = ArgValueCandidates::new(completion::months))]
        month: Option<u32>,

        /// Calendar year [default: current year]
        #[arg(short, long)]
        year: Option<i32>,
    },

    /// Show your weekly time logs (alias: w)
    ///
    /// Examples:
    ///   jtime week               current week
    ///   jtime week -p            previous week
    ///   jtime week -c            use cached data
    #[command(alias = "w", verbatim_doc_comment)]
    Week {
        /// Use cached data
        #[arg(short, long)]
        cache: bool,

        /// Show the previous week
        #[arg(short, long)]
        prev: bool,
    },

    /// Show or change the configuration (alias: c)
    ///
    /// Without options prints the current configuration.
    ///
    /// Examples:
    ///   jtime config --url jira.example.com --token <TOKEN>
    ///   jtime config --nager-country-code DE
    ///   jtime config --work-hours-per-day 7.5
    #[command(alias = "c", verbatim_doc_comment)]
    Config {
        /// Jira host, e.g. jira.example.com
        #[arg(long, add = ArgValueCandidates::new(completion::jira_urls))]
        url: Option<String>,

        /// Jira personal access token
        #[arg(long)]
        token: Option<String>,

        /// Nager.Date API URL used for public holidays (no value resets to default)
        #[arg(long, add = ArgValueCandidates::new(completion::nager_urls))]
        nager_url: Option<Option<String>>,

        /// Country code for public holidays, e.g. PL (no value resets to default)
        #[arg(long, add = ArgValueCandidates::new(completion::country_codes))]
        nager_country_code: Option<Option<String>>,

        /// Show Saturday and Sunday in calendars
        #[arg(long)]
        show_weekends: Option<bool>,

        /// Working hours per day, used for remaining/overtime [default: 8]
        #[arg(long, add = ArgValueCandidates::new(completion::work_hours))]
        work_hours_per_day: Option<f32>,

        /// Show remaining time per day in calendars [default: true]
        #[arg(long)]
        show_remaining_per_day: Option<bool>,
    },

    /// Update jtime to the latest version (alias: u)
    #[command(alias = "u")]
    Update,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn month_and_peek_accept_explicit_year() {
        let cli = Cli::try_parse_from(["jtime", "month", "-m", "12", "--year", "2026", "--cache"])
            .unwrap();
        assert!(matches!(
            cli.command,
            Commands::Month {
                month: Some(12),
                year: Some(2026),
                cache: true
            }
        ));
        let cli = Cli::try_parse_from([
            "jtime",
            "peek",
            "synthetic-user",
            "-m",
            "12",
            "--year",
            "2026",
        ])
        .unwrap();
        assert!(matches!(
            cli.command,
            Commands::Peek {
                month: Some(12),
                year: Some(2026),
                ..
            }
        ));
        let cli = Cli::try_parse_from(["jtime", "month"]).unwrap();
        assert!(matches!(
            cli.command,
            Commands::Month {
                month: None,
                year: None,
                ..
            }
        ));
    }
}
