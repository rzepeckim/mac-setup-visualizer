use shared::{BattleRound, BattleScore, ItemCategory, Side};

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Profile {
    pub ram_gb: i64,
    pub gui_apps: i64,
    pub cli_tools: i64,
    pub frameworks: i64,
    pub languages: i64,
}

impl Profile {
    pub fn from_counts(
        ram_gb: Option<i32>,
        counts: impl IntoIterator<Item = (ItemCategory, i64)>,
    ) -> Self {
        let mut profile = Profile {
            ram_gb: ram_gb.unwrap_or(0).into(),
            ..Profile::default()
        };
        for (category, n) in counts {
            match category {
                ItemCategory::GuiApp => profile.gui_apps += n,
                ItemCategory::CliTool => profile.cli_tools += n,
                ItemCategory::Framework => profile.frameworks += n,
                ItemCategory::Language => profile.languages += n,
            }
        }
        profile
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub winner: Option<Side>,
    pub score: BattleScore,
}

pub fn compare(challenger: &Profile, opponent: &Profile) -> Outcome {
    let rounds = [
        ("ram_gb", challenger.ram_gb, opponent.ram_gb),
        ("gui_apps", challenger.gui_apps, opponent.gui_apps),
        ("cli_tools", challenger.cli_tools, opponent.cli_tools),
        ("frameworks", challenger.frameworks, opponent.frameworks),
        ("languages", challenger.languages, opponent.languages),
    ];

    let mut score = BattleScore {
        challenger: 0,
        opponent: 0,
        rounds: Vec::with_capacity(rounds.len()),
    };
    for (metric, c, o) in rounds {
        match c.cmp(&o) {
            std::cmp::Ordering::Greater => score.challenger += 1,
            std::cmp::Ordering::Less => score.opponent += 1,
            std::cmp::Ordering::Equal => {}
        }
        score.rounds.push(BattleRound {
            metric: metric.to_string(),
            challenger: c,
            opponent: o,
        });
    }

    let winner = match score.challenger.cmp(&score.opponent) {
        std::cmp::Ordering::Greater => Some(Side::Challenger),
        std::cmp::Ordering::Less => Some(Side::Opponent),
        std::cmp::Ordering::Equal => None,
    };
    Outcome { winner, score }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(ram_gb: i64, gui: i64, cli: i64, fw: i64, lang: i64) -> Profile {
        Profile {
            ram_gb,
            gui_apps: gui,
            cli_tools: cli,
            frameworks: fw,
            languages: lang,
        }
    }

    #[test]
    fn challenger_wins_with_more_rounds() {
        let out = compare(&profile(32, 5, 10, 2, 3), &profile(16, 8, 4, 1, 3));
        assert_eq!(out.winner, Some(Side::Challenger));
        assert_eq!((out.score.challenger, out.score.opponent), (3, 1));
    }

    #[test]
    fn opponent_wins_with_more_rounds() {
        let out = compare(&profile(8, 1, 1, 1, 1), &profile(16, 2, 2, 2, 1));
        assert_eq!(out.winner, Some(Side::Opponent));
        assert_eq!((out.score.challenger, out.score.opponent), (0, 4));
    }

    #[test]
    fn equal_profiles_draw() {
        let p = profile(16, 3, 3, 3, 3);
        let out = compare(&p, &p);
        assert_eq!(out.winner, None);
        assert_eq!((out.score.challenger, out.score.opponent), (0, 0));
    }

    #[test]
    fn split_rounds_draw() {
        let out = compare(&profile(32, 0, 0, 0, 0), &profile(16, 1, 0, 0, 0));
        assert_eq!(out.winner, None);
        assert_eq!((out.score.challenger, out.score.opponent), (1, 1));
    }

    #[test]
    fn rounds_report_every_metric() {
        let out = compare(&profile(1, 2, 3, 4, 5), &profile(5, 4, 3, 2, 1));
        let metrics: Vec<_> = out.score.rounds.iter().map(|r| r.metric.as_str()).collect();
        assert_eq!(
            metrics,
            ["ram_gb", "gui_apps", "cli_tools", "frameworks", "languages"]
        );
    }

    #[test]
    fn profile_sums_counts_per_category() {
        let p = Profile::from_counts(
            Some(16),
            [
                (ItemCategory::GuiApp, 2),
                (ItemCategory::Language, 3),
                (ItemCategory::GuiApp, 1),
            ],
        );
        assert_eq!(p, profile(16, 3, 0, 0, 3));
        assert_eq!(Profile::from_counts(None, []).ram_gb, 0);
    }
}
