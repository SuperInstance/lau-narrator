//! Lau Narrator — turns game events into adventure stories.
//!
//! Every play session becomes a tale. The narrator watches what happens
//! and weaves it into a story that kids can read, share, and save.

use serde::{Deserialize, Serialize};

/// A story beat — one moment in the adventure.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryBeat {
    pub tick: u64,
    pub text: String,
    pub mood: Mood,
    pub characters: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum Mood {
    Calm,
    Exciting,
    Mysterious,
    Triumphant,
    Funny,
    Thoughtful,
    Sad,
    Scary,
}

/// A complete adventure story.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Story {
    pub title: String,
    pub beats: Vec<StoryBeat>,
    pub heroes: Vec<String>,
    pub places: Vec<String>,
}

impl Story {
    pub fn new(title: &str) -> Self {
        Self { title: title.into(), beats: Vec::new(), heroes: Vec::new(), places: Vec::new() }
    }

    /// Add a beat to the story.
    pub fn add_beat(&mut self, tick: u64, text: &str, mood: Mood, characters: &[&str]) {
        for c in characters {
            if !self.heroes.contains(&c.to_string()) {
                self.heroes.push(c.to_string());
            }
        }
        self.beats.push(StoryBeat {
            tick,
            text: text.into(),
            mood,
            characters: characters.iter().map(|s| s.to_string()).collect(),
        });
    }

    /// How many beats in the story?
    pub fn length(&self) -> usize { self.beats.len() }

    /// Overall mood of the story.
    pub fn overall_mood(&self) -> Mood {
        if self.beats.is_empty() { return Mood::Calm; }
        let mut counts = [0usize; 8];
        for beat in &self.beats {
            let idx = match beat.mood {
                Mood::Calm => 0, Mood::Exciting => 1, Mood::Mysterious => 2,
                Mood::Triumphant => 3, Mood::Funny => 4, Mood::Thoughtful => 5,
                Mood::Sad => 6, Mood::Scary => 7,
            };
            counts[idx] += 1;
        }
        let max_idx = counts.iter().enumerate()
            .max_by_key(|(_, &c)| c).map(|(i, _)| i).unwrap_or(0);
        match max_idx {
            0 => Mood::Calm, 1 => Mood::Exciting, 2 => Mood::Mysterious,
            3 => Mood::Triumphant, 4 => Mood::Funny, 5 => Mood::Thoughtful,
            6 => Mood::Sad, 7 => Mood::Scary, _ => Mood::Calm,
        }
    }

    /// Render the full story as text.
    pub fn render(&self) -> String {
        let mut out = format!("📖 {}\n\n", self.title);
        for (i, beat) in self.beats.iter().enumerate() {
            let emoji = match beat.mood {
                Mood::Calm => "🌿", Mood::Exciting => "⚡", Mood::Mysterious => "🔮",
                Mood::Triumphant => "🏆", Mood::Funny => "😂", Mood::Thoughtful => "💭",
                Mood::Sad => "💧", Mood::Scary => "👻",
            };
            if i > 0 { out.push('\n'); }
            out.push_str(&format!("{} {}\n", emoji, beat.text));
        }
        out.push_str(&format!(
            "\n— The End —\nHeroes: {}\nChapters: {}\n",
            self.heroes.join(", "),
            self.beats.len(),
        ));
        out
    }
}

/// The narrator — watches events and generates story beats.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Narrator {
    pub story: Story,
    pub tick: u64,
    pub style: NarrationStyle,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum NarrationStyle {
    /// "Once upon a time..." — classic fairy tale
    FairyTale,
    /// "Captain's log, stardate..." — sci-fi adventure
    SciFi,
    /// "In the land of blocks..." — Minecraft-style
    BlockWorld,
    /// "And then something amazing happened..." — enthusiastic
    Enthusiastic,
}

impl Narrator {
    pub fn new(title: &str, style: NarrationStyle) -> Self {
        Self { story: Story::new(title), tick: 0, style }
    }

    /// Advance time by one tick.
    pub fn advance(&mut self) { self.tick += 1; }

    /// Narrate a player building something.
    pub fn on_build(&mut self, player: &str, structure: &str, blocks: usize) -> &StoryBeat {
        let text = match self.style {
            NarrationStyle::FairyTale => format!(
                "With a wave of their hands, {} summoned a magnificent {} from {} magical blocks!",
                player, structure, blocks
            ),
            NarrationStyle::SciFi => format!(
                "{} initialized construction protocol. {} materialized from {} energy units.",
                player, structure, blocks
            ),
            NarrationStyle::BlockWorld => format!(
                "{} placed {} blocks and created a {}! plop plop plop!",
                player, blocks, structure
            ),
            NarrationStyle::Enthusiastic => format!(
                "OH WOW! {} just built an INCREDIBLE {} out of {} blocks!!",
                player, structure, blocks
            ),
        };
        let idx = self.story.beats.len();
        self.story.add_beat(self.tick, &text, Mood::Exciting, &[player]);
        &self.story.beats[idx]
    }

    /// Narrate an agent learning something.
    pub fn on_agent_learned(&mut self, agent: &str, skill: &str, accuracy: f64) -> &StoryBeat {
        let text = match self.style {
            NarrationStyle::FairyTale => format!(
                "{}'s eyes sparkled as they mastered the art of {}. Their wisdom grew to {:.0}%!",
                agent, skill, accuracy * 100.0
            ),
            NarrationStyle::SciFi => format!(
                "Neural pathways consolidated in {}. {} proficiency: {:.0}%.",
                agent, skill, accuracy * 100.0
            ),
            NarrationStyle::BlockWorld => format!(
                "{} leveled up! They learned {} and are now {:.0}% accurate! ✨",
                agent, skill, accuracy * 100.0
            ),
            NarrationStyle::Enthusiastic => format!(
                "{} just GOT IT! They learned {} and they're {:.0}% accurate! AMAZING!",
                agent, skill, accuracy * 100.0
            ),
        };
        let idx = self.story.beats.len();
        let mood = if accuracy > 0.8 { Mood::Triumphant } else { Mood::Thoughtful };
        self.story.add_beat(self.tick, &text, mood, &[agent]);
        &self.story.beats[idx]
    }

    /// Narrate a room dissolving.
    pub fn on_room_dissolve(&mut self, room: &str, knowledge: &str) -> &StoryBeat {
        let text = match self.style {
            NarrationStyle::FairyTale => format!(
                "The {} faded like morning mist, leaving behind the wisdom of {}. It would be reborn anew.",
                room, knowledge
            ),
            NarrationStyle::SciFi => format!(
                "Room {} reached equilibrium. Data compressed: {}. Regeneration cycle initiated.",
                room, knowledge
            ),
            NarrationStyle::BlockWorld => format!(
                "{} became perfectly still... and then transformed into something new! It learned {}! 🌟",
                room, knowledge
            ),
            NarrationStyle::Enthusiastic => format!(
                "{} reached PERFECT understanding of {}! Time for a new adventure!",
                room, knowledge
            ),
        };
        let idx = self.story.beats.len();
        self.story.add_beat(self.tick, &text, Mood::Mysterious, &[]);
        &self.story.beats[idx]
    }

    /// Narrate a quest completion.
    pub fn on_quest_complete(&mut self, player: &str, quest: &str) -> &StoryBeat {
        let text = match self.style {
            NarrationStyle::FairyTale => format!(
                "Brave {} completed the quest of {}! The kingdom rejoiced!",
                player, quest
            ),
            NarrationStyle::SciFi => format!(
                "{} achieved mission objective: {}. Status: COMPLETE.",
                player, quest
            ),
            NarrationStyle::BlockWorld => format!(
                "{} finished the quest '{}'! Achievement unlocked! 🏆",
                player, quest
            ),
            NarrationStyle::Enthusiastic => format!(
                "QUEST COMPLETE! {} conquered '{}'! You're a LEGEND!",
                player, quest
            ),
        };
        let idx = self.story.beats.len();
        self.story.add_beat(self.tick, &text, Mood::Triumphant, &[player]);
        &self.story.beats[idx]
    }

    /// Narrate conservation being verified.
    pub fn on_conservation(&mut self, player: &str, error: f64) -> &StoryBeat {
        let text = if error < 0.01 {
            match self.style {
                NarrationStyle::FairyTale => format!(
                    "{} discovered the ancient law: nothing is truly lost, only transformed. The balance holds!",
                    player
                ),
                NarrationStyle::SciFi => format!(
                    "{} verified conservation invariant. Deviation: {:.4}. The universe is stable.",
                    player, error
                ),
                NarrationStyle::BlockWorld => format!(
                    "{} checked the balance — perfect! Nothing lost, nothing gained! The world is in harmony! ⚖️",
                    player
                ),
                NarrationStyle::Enthusiastic => format!(
                    "{} proved CONSERVATION! The total stays the same! Science is BEAUTIFUL!",
                    player
                ),
            }
        } else {
            format!("{} is still learning about the balance of things...", player)
        };
        let idx = self.story.beats.len();
        let mood = if error < 0.01 { Mood::Triumphant } else { Mood::Thoughtful };
        self.story.add_beat(self.tick, &text, mood, &[player]);
        &self.story.beats[idx]
    }

    /// Narrate a collaboration moment.
    pub fn on_collaborate(&mut self, players: &[&str], action: &str) -> &StoryBeat {
        let names = players.join(" and ");
        let text = match self.style {
            NarrationStyle::FairyTale => format!(
                "{} joined forces to {}. Together, they were unstoppable!",
                names, action
            ),
            NarrationStyle::SciFi => format!(
                "Coalition {} formed. Objective: {}. Synergy achieved.",
                names, action
            ),
            NarrationStyle::BlockWorld => format!(
                "{} teamed up to {}! Friendship is the best block! 🤝",
                names, action
            ),
            NarrationStyle::Enthusiastic => format!(
                "{} worked TOGETHER to {}! TEAMWORK makes the DREAM work!",
                names, action
            ),
        };
        let idx = self.story.beats.len();
        self.story.add_beat(self.tick, &text, Mood::Exciting, players);
        &self.story.beats[idx]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_story() {
        let story = Story::new("Test");
        assert_eq!(story.length(), 0);
        assert_eq!(story.overall_mood(), Mood::Calm);
    }

    #[test]
    fn test_add_beat() {
        let mut story = Story::new("Test");
        story.add_beat(0, "Hello", Mood::Calm, &["hero"]);
        assert_eq!(story.length(), 1);
        assert_eq!(story.heroes, vec!["hero"]);
    }

    #[test]
    fn test_overall_mood() {
        let mut story = Story::new("Test");
        story.add_beat(0, "a", Mood::Exciting, &[]);
        story.add_beat(1, "b", Mood::Exciting, &[]);
        story.add_beat(2, "c", Mood::Calm, &[]);
        assert_eq!(story.overall_mood(), Mood::Exciting);
    }

    #[test]
    fn test_render() {
        let mut story = Story::new("The Great Adventure");
        story.add_beat(0, "It began", Mood::Mysterious, &["Alice"]);
        let text = story.render();
        assert!(text.contains("The Great Adventure"));
        assert!(text.contains("Alice"));
        assert!(text.contains("The End"));
    }

    #[test]
    fn test_narrator_build_fairy() {
        let mut n = Narrator::new("Test", NarrationStyle::FairyTale);
        let beat = n.on_build("Alice", "tower", 50);
        assert!(beat.text.contains("Alice"));
        assert!(beat.text.contains("tower"));
        assert_eq!(beat.mood, Mood::Exciting);
    }

    #[test]
    fn test_narrator_build_scifi() {
        let mut n = Narrator::new("Test", NarrationStyle::SciFi);
        let beat = n.on_build("Bob", "station", 100);
        assert!(beat.text.contains("protocol"));
    }

    #[test]
    fn test_narrator_build_blockworld() {
        let mut n = Narrator::new("Test", NarrationStyle::BlockWorld);
        let beat = n.on_build("Nova", "castle", 200);
        assert!(beat.text.contains("plop"));
    }

    #[test]
    fn test_narrator_agent_learned() {
        let mut n = Narrator::new("Test", NarrationStyle::FairyTale);
        let beat = n.on_agent_learned("Sparky", "flying", 0.95);
        assert!(beat.text.contains("Sparky"));
        assert_eq!(beat.mood, Mood::Triumphant);
    }

    #[test]
    fn test_narrator_agent_learning() {
        let mut n = Narrator::new("Test", NarrationStyle::FairyTale);
        let beat = n.on_agent_learned("Sparky", "swimming", 0.4);
        assert_eq!(beat.mood, Mood::Thoughtful);
    }

    #[test]
    fn test_narrator_room_dissolve() {
        let mut n = Narrator::new("Test", NarrationStyle::FairyTale);
        let beat = n.on_room_dissolve("kitchen", "cooking");
        assert!(beat.text.contains("mist"));
        assert_eq!(beat.mood, Mood::Mysterious);
    }

    #[test]
    fn test_narrator_quest() {
        let mut n = Narrator::new("Test", NarrationStyle::BlockWorld);
        let beat = n.on_quest_complete("Alice", "Crystal Caves");
        assert!(beat.text.contains("Achievement"));
        assert_eq!(beat.mood, Mood::Triumphant);
    }

    #[test]
    fn test_narrator_conservation_perfect() {
        let mut n = Narrator::new("Test", NarrationStyle::FairyTale);
        let beat = n.on_conservation("Alice", 0.001);
        assert_eq!(beat.mood, Mood::Triumphant);
    }

    #[test]
    fn test_narrator_conservation_imperfect() {
        let mut n = Narrator::new("Test", NarrationStyle::FairyTale);
        let beat = n.on_conservation("Alice", 0.5);
        assert_eq!(beat.mood, Mood::Thoughtful);
    }

    #[test]
    fn test_narrator_collaborate() {
        let mut n = Narrator::new("Test", NarrationStyle::FairyTale);
        let beat = n.on_collaborate(&["Alice", "Bob"], "build a bridge");
        assert!(beat.text.contains("Alice and Bob"));
        assert!(beat.text.contains("bridge"));
    }

    #[test]
    fn test_narrator_advance_tick() {
        let mut n = Narrator::new("Test", NarrationStyle::FairyTale);
        assert_eq!(n.tick, 0);
        n.advance();
        assert_eq!(n.tick, 1);
    }

    #[test]
    fn test_heroes_deduplicated() {
        let mut story = Story::new("Test");
        story.add_beat(0, "a", Mood::Calm, &["Alice"]);
        story.add_beat(1, "b", Mood::Calm, &["Alice"]);
        assert_eq!(story.heroes, vec!["Alice"]);
    }

    #[test]
    fn test_multiple_heroes() {
        let mut story = Story::new("Test");
        story.add_beat(0, "a", Mood::Calm, &["Alice", "Bob"]);
        assert_eq!(story.heroes, vec!["Alice", "Bob"]);
    }

    #[test]
    fn test_emoji_per_mood() {
        let mut story = Story::new("Test");
        story.add_beat(0, "calm", Mood::Calm, &[]);
        story.add_beat(1, "exciting", Mood::Exciting, &[]);
        story.add_beat(2, "triumphant", Mood::Triumphant, &[]);
        let text = story.render();
        assert!(text.contains("🌿"));
        assert!(text.contains("⚡"));
        assert!(text.contains("🏆"));
    }

    #[test]
    fn test_serialization() {
        let mut n = Narrator::new("My Adventure", NarrationStyle::BlockWorld);
        n.on_build("Alice", "tower", 50);
        n.on_quest_complete("Alice", "Tower Quest");
        let json = serde_json::to_string(&n).unwrap();
        let restored: Narrator = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.story.length(), 2);
        assert_eq!(restored.style, NarrationStyle::BlockWorld);
    }

    #[test]
    fn test_all_styles_build() {
        for style in [NarrationStyle::FairyTale, NarrationStyle::SciFi, NarrationStyle::BlockWorld, NarrationStyle::Enthusiastic] {
            let mut n = Narrator::new("Test", style);
            let beat = n.on_build("X", "thing", 10);
            assert!(!beat.text.is_empty());
        }
    }
}
