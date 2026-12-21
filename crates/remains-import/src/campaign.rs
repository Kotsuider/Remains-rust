//! Campaign definitions are independent of an active session and the loaded room banks.
use super::{Result, abc, attributes};
use quick_xml::{Reader, events::Event};
use remains_data::classes::{Game, Node, QuestSave, Value};
use std::collections::HashMap;

#[derive(Default)]
pub struct CampaignData {
    pub lands: Vec<Node>,
    pub quests: HashMap<String, Node>,
}

impl CampaignData {
    pub fn from_swf(bytes: &[u8]) -> Result<Self> {
        let mut reader = Reader::from_str(abc::game_data(bytes)?);
        let mut data = Self::default();
        let mut depth = 0usize;
        let mut current: Option<Node> = None;
        loop {
            let event = reader.read_event()?;
            if let Event::Start(ref e) | Event::Empty(ref e) = event {
                match (depth, e.name().as_ref()) {
                    (1, b"land" | b"quest") => {
                        current = Some(Node {
                            attrs: attributes(e)?,
                            ..Default::default()
                        })
                    }
                    (2, tag) if current.is_some() => {
                        let node = current.as_mut().unwrap();
                        match tag {
                            b"options" => node.options = attributes(e)?,
                            b"prob" => node
                                .trials
                                .push(attributes(e)?.remove("id").unwrap_or_default()),
                            b"q" => node.quests.push(Node {
                                attrs: attributes(e)?,
                                ..Default::default()
                            }),
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            let end = match &event {
                Event::Start(_) => {
                    depth += 1;
                    continue;
                }
                Event::End(e) => {
                    depth = depth.checked_sub(1).ok_or("Unexpected closing tag")?;
                    e.name()
                }
                Event::Empty(e) => e.name(),
                Event::Eof if depth == 0 => break,
                Event::Eof => return Err("Incomplete GameData".into()),
                _ => continue,
            };
            if depth == 1
                && let Some(node) = current.take()
            {
                match end.as_ref() {
                    b"land" => data.lands.push(node),
                    b"quest" => {
                        data.quests.insert(
                            node.attrs.get("id").ok_or("Missing quest id")?.clone(),
                            node,
                        );
                    }
                    _ => return Err("Invalid GameData element".into()),
                }
            }
        }
        Ok(data)
    }

    pub fn new_game(&self, banks: &HashMap<String, Value>) -> Game {
        Game::new(self.lands.iter().cloned(), banks)
    }

    pub fn add_quest(&self, game: &mut Game, id: &str, save: Option<&QuestSave>) -> Option<usize> {
        Some(
            game.quests
                .add(&mut game.triggers, self.quests.get(id)?, save, None),
        )
    }
}
