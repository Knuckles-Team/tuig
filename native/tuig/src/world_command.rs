//! `/world <query>` command parsing: text-first world queries through
//! arbora's door.
//!
//! Each subcommand parses into one served `world.*` operation and its JSON
//! payload, validated locally before any network: a missing argument, a bad
//! number, an out-of-range coordinate, an antimeridian-crossing box or an
//! inverted window refuses here with the command's closed error enum, never
//! at the gateway. The served family (ARBORA-WORLD-R001..R008) owns the
//! answers; this module owns only the door's local checks.
// spec: TUIG-RUNTIME-R018

use serde_json::{Value, json};

/// The command prefix the composer parses.
pub const COMMAND: &str = "/world";

/// One parsed world query: a served operation, its payload and the question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldCommand {
    operation: String,
    payload: Value,
    question: String,
}

/// The closed local refusal enum: nothing here reaches the network.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldCommandError {
    UnknownQuery,
    MissingArgument,
    MalformedNumber,
    OutOfRange,
    InvertedWindow,
}

impl WorldCommandError {
    /// The honest status line for a refusal at the door.
    pub fn message(self) -> &'static str {
        match self {
            Self::UnknownQuery => "The /world family has no such query.",
            Self::MissingArgument => "The /world query is missing an argument.",
            Self::MalformedNumber => "The /world query carries a number the door cannot read.",
            Self::OutOfRange => "The /world query is out of range.",
            Self::InvertedWindow => "The /world window runs backwards; swap its bounds.",
        }
    }
}

impl WorldCommand {
    /// Recognize a composed draft as a world command. A draft that is not a
    /// world query is `Ok(None)`; a world query the door refuses locally is
    /// the `Err`, so a malformed draft surfaces at the door and never falls
    /// through to a submitted task.
    pub fn parse_command(text: &str) -> Result<Option<Self>, WorldCommandError> {
        let Some(rest) = text.strip_prefix(COMMAND) else {
            return Ok(None);
        };
        if !rest.is_empty() && !rest.starts_with(|c: char| c.is_whitespace()) {
            return Ok(None);
        }
        Self::parse(rest.trim()).map(Some)
    }

    /// Split into a subcommand and arguments; validate locally.
    pub fn parse(input: &str) -> Result<Self, WorldCommandError> {
        let mut parts = input.split_whitespace();
        let query = parts.next().ok_or(WorldCommandError::MissingArgument)?;
        let rest: Vec<&str> = parts.collect();
        match query {
            "nearby" => Self::parse_nearby(&rest, input),
            "bbox" => Self::parse_bbox(&rest, input),
            "track" => Self::parse_track(&rest, input),
            "timeline" => Self::parse_timeline(&rest, input),
            "layers" => Ok(Self::new("world.layers.rollup", json!({}), input)),
            "resolve" => Self::parse_resolve(&rest, input),
            _ => Err(WorldCommandError::UnknownQuery),
        }
    }

    fn new(operation: &str, payload: Value, input: &str) -> Self {
        Self {
            operation: operation.to_owned(),
            payload,
            question: format!("{COMMAND} {input}"),
        }
    }

    fn number(token: &str) -> Result<f64, WorldCommandError> {
        token
            .parse::<f64>()
            .map_err(|_| WorldCommandError::MalformedNumber)
    }

    fn three_numbers(rest: &[&str]) -> Result<(f64, f64, f64), WorldCommandError> {
        if rest.len() < 3 {
            return Err(WorldCommandError::MissingArgument);
        }
        Ok((
            Self::number(rest[0])?,
            Self::number(rest[1])?,
            Self::number(rest[2])?,
        ))
    }

    fn check_point(lat: f64, lon: f64) -> Result<(), WorldCommandError> {
        if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
            return Err(WorldCommandError::OutOfRange);
        }
        Ok(())
    }

    /// A time bound is an epoch number or an ISO-8601 string; the served
    /// family's `parse_time` reads either, so the command passes either.
    fn time_bound(token: &str) -> Result<Value, WorldCommandError> {
        match token.parse::<f64>() {
            Ok(number) => Ok(json!(number)),
            Err(_) => {
                if token.is_empty() || token.len() > 64 || token.chars().any(char::is_control) {
                    return Err(WorldCommandError::MalformedNumber);
                }
                Ok(json!(token))
            }
        }
    }

    fn add_limit(
        payload: &mut Value,
        rest: &[&str],
        position: usize,
    ) -> Result<(), WorldCommandError> {
        let Some(token) = rest.get(position) else {
            return Ok(());
        };
        let limit = Self::number(token)?;
        if !(1.0..=512.0).contains(&limit) || limit.fract() != 0.0 {
            return Err(WorldCommandError::OutOfRange);
        }
        payload
            .as_object_mut()
            .ok_or(WorldCommandError::UnknownQuery)?
            .insert("limit".to_owned(), json!(limit as u64));
        Ok(())
    }

    /// The served operation this command reaches.
    pub fn operation(&self) -> &str {
        &self.operation
    }

    /// The JSON object payload, sent unchanged.
    pub fn payload(&self) -> &Value {
        &self.payload
    }

    /// The question text the view renders above the table.
    pub fn question(&self) -> &str {
        &self.question
    }
}

/// The door's per-query parsers: one query per function, each refusing
/// its own case, so the dispatcher above stays a readable map.
impl WorldCommand {
    fn parse_nearby(rest: &[&str], input: &str) -> Result<Self, WorldCommandError> {
        let (lat, lon, radius) = Self::three_numbers(rest)?;
        Self::check_point(lat, lon)?;
        if radius <= 0.0 || radius > 20_000.0 {
            return Err(WorldCommandError::OutOfRange);
        }
        let mut payload = json!({
            "latitude": lat,
            "longitude": lon,
            "radius_km": radius,
        });
        Self::add_limit(&mut payload, rest, 3)?;
        Ok(Self::new("world.nearby", payload, input))
    }

    fn parse_bbox(rest: &[&str], input: &str) -> Result<Self, WorldCommandError> {
        if rest.len() < 4 {
            return Err(WorldCommandError::MissingArgument);
        }
        let west = Self::number(rest[0])?;
        let south = Self::number(rest[1])?;
        let east = Self::number(rest[2])?;
        let north = Self::number(rest[3])?;
        Self::check_point(south, west)?;
        Self::check_point(north, east)?;
        // The served family refuses antimeridian-crossing boxes; the
        // command refuses them at the door, naming the same limit.
        if west > east || south > north {
            return Err(WorldCommandError::OutOfRange);
        }
        let mut payload = json!({
            "west": west,
            "south": south,
            "east": east,
            "north": north,
        });
        Self::add_limit(&mut payload, rest, 4)?;
        Ok(Self::new("world.bbox", payload, input))
    }

    /// A served asset or entity name: present, sane in length, control-free.
    fn identifier(token: Option<&str>) -> Result<String, WorldCommandError> {
        let value = token.ok_or(WorldCommandError::MissingArgument)?;
        if value.is_empty() || value.len() > 512 || value.chars().any(char::is_control) {
            return Err(WorldCommandError::OutOfRange);
        }
        Ok(value.to_owned())
    }

    fn parse_track(rest: &[&str], input: &str) -> Result<Self, WorldCommandError> {
        let asset = Self::identifier(rest.first().copied())?;
        Ok(Self::new("world.track", json!({ "asset": asset }), input))
    }

    fn parse_timeline(rest: &[&str], input: &str) -> Result<Self, WorldCommandError> {
        if rest.len() < 2 {
            return Err(WorldCommandError::MissingArgument);
        }
        let start = Self::time_bound(rest[0])?;
        let end = Self::time_bound(rest[1])?;
        // An inverted window refuses at the door, as the family does.
        if let (Some(from), Some(to)) = (start.as_f64(), end.as_f64())
            && from > to
        {
            return Err(WorldCommandError::InvertedWindow);
        }
        let mut payload = json!({ "start": start, "end": end });
        Self::add_limit(&mut payload, rest, 2)?;
        Ok(Self::new("world.timeline", payload, input))
    }

    fn parse_resolve(rest: &[&str], input: &str) -> Result<Self, WorldCommandError> {
        let entity = Self::identifier(rest.first().copied())?;
        Ok(Self::new(
            "world.entity.resolve",
            json!({ "entity": entity }),
            input,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The parsed command a composed draft must yield.
    fn world(text: &str) -> WorldCommand {
        WorldCommand::parse_command(text)
            .expect("a world draft")
            .expect("a parsed command")
    }

    #[test]
    fn nearby_routes_to_the_served_operation() {
        let command = world("/world nearby 52.52 13.405 50");
        assert_eq!(command.operation(), "world.nearby");
        assert_eq!(command.payload()["latitude"].as_f64(), Some(52.52));
        assert_eq!(command.payload()["longitude"].as_f64(), Some(13.405));
        assert_eq!(command.payload()["radius_km"].as_f64(), Some(50.0));
        assert!(command.payload().get("limit").is_none());
        assert_eq!(command.question(), "/world nearby 52.52 13.405 50");
        // An explicit limit passes through.
        let limited = world("/world nearby 52.52 13.405 50 16");
        assert_eq!(limited.payload()["limit"].as_u64(), Some(16));
    }

    #[test]
    fn bbox_track_timeline_layers_and_resolve_route_their_operations() {
        let bbox = world("/world bbox 13 52 14 53");
        assert_eq!(bbox.operation(), "world.bbox");
        assert_eq!(bbox.payload()["west"].as_f64(), Some(13.0));
        assert_eq!(bbox.payload()["north"].as_f64(), Some(53.0));

        let track = world("/world track D-ABCD");
        assert_eq!(track.operation(), "world.track");
        assert_eq!(track.payload()["asset"].as_str(), Some("D-ABCD"));

        let timeline = world("/world timeline 1733443200 1733443300");
        assert_eq!(timeline.operation(), "world.timeline");
        assert_eq!(timeline.payload()["start"].as_f64(), Some(1733443200.0));
        // An ISO bound passes through as a string, as the family reads it.
        let iso = world("/world timeline 2024-12-06T00:00:00Z 2024-12-07T00:00:00Z");
        assert_eq!(
            iso.payload()["start"].as_str(),
            Some("2024-12-06T00:00:00Z")
        );

        let layers = world("/world layers");
        assert_eq!(layers.operation(), "world.layers.rollup");
        assert_eq!(layers.payload(), &json!({}));

        let resolve = world("/world resolve fix:D-ABCD:1733443200");
        assert_eq!(resolve.operation(), "world.entity.resolve");
        assert_eq!(
            resolve.payload()["entity"].as_str(),
            Some("fix:D-ABCD:1733443200")
        );
    }

    #[test]
    fn the_door_refuses_locally() {
        // A missing argument, a bad number, an out-of-range point or radius.
        assert_eq!(
            WorldCommand::parse("nearby 52.5 13.4"),
            Err(WorldCommandError::MissingArgument)
        );
        assert_eq!(
            WorldCommand::parse("nearby abc 13.4 50"),
            Err(WorldCommandError::MalformedNumber)
        );
        assert_eq!(
            WorldCommand::parse("nearby 91 13.4 50"),
            Err(WorldCommandError::OutOfRange)
        );
        assert_eq!(
            WorldCommand::parse("nearby 52.5 13.4 0"),
            Err(WorldCommandError::OutOfRange)
        );
        assert_eq!(
            WorldCommand::parse("nearby 52.5 13.4 30000"),
            Err(WorldCommandError::OutOfRange)
        );
        // The antimeridian-crossing box refuses at the door, as the family does.
        assert_eq!(
            WorldCommand::parse("bbox 14 52 13 53"),
            Err(WorldCommandError::OutOfRange)
        );
        assert_eq!(
            WorldCommand::parse("bbox 13 53 14 52"),
            Err(WorldCommandError::OutOfRange)
        );
        // An inverted numeric window refuses; an ISO pair passes through.
        assert_eq!(
            WorldCommand::parse("timeline 1733443300 1733443200"),
            Err(WorldCommandError::InvertedWindow)
        );
        // An unknown query and a non-command never reach the network.
        assert_eq!(
            WorldCommand::parse("gossip 1"),
            Err(WorldCommandError::UnknownQuery)
        );
        assert_eq!(WorldCommand::parse_command("/worldx 1"), Ok(None));
        assert_eq!(WorldCommand::parse_command("near 52.5 13.4 50"), Ok(None));
        // A malformed world draft surfaces its refusal at the door; a bare
        // prefix is a missing query, not a submitted task.
        assert_eq!(
            WorldCommand::parse_command("/world nearby abc 13.4 50"),
            Err(WorldCommandError::MalformedNumber)
        );
        assert_eq!(
            WorldCommand::parse_command("/world"),
            Err(WorldCommandError::MissingArgument)
        );
    }

    #[test]
    fn every_door_arm_refuses_its_own_case() {
        // A box with fewer than four corners refuses the missing argument.
        assert_eq!(
            WorldCommand::parse("bbox 13 52 14"),
            Err(WorldCommandError::MissingArgument)
        );
        // A corner off the sphere refuses out-of-range.
        assert_eq!(
            WorldCommand::parse("bbox 13 91 14 53"),
            Err(WorldCommandError::OutOfRange)
        );
        // A timeline with one bound refuses the missing argument.
        assert_eq!(
            WorldCommand::parse("timeline 1733443200"),
            Err(WorldCommandError::MissingArgument)
        );
        // A resolve without its entity refuses the missing argument.
        assert_eq!(
            WorldCommand::parse("resolve"),
            Err(WorldCommandError::MissingArgument)
        );
        // An over-long or control-bearing asset or entity refuses out-of-range.
        let long = "x".repeat(513);
        assert_eq!(
            WorldCommand::parse(&format!("track {long}")),
            Err(WorldCommandError::OutOfRange)
        );
        assert_eq!(
            WorldCommand::parse("track a\u{7}"),
            Err(WorldCommandError::OutOfRange)
        );
        assert_eq!(
            WorldCommand::parse(&format!("resolve {long}")),
            Err(WorldCommandError::OutOfRange)
        );
        // An over-long or control-bearing time bound refuses the malformed
        // number, as the served family's bound parser would refuse it.
        assert_eq!(
            WorldCommand::parse(&format!("timeline {} 1733443200", "x".repeat(65))),
            Err(WorldCommandError::MalformedNumber)
        );
        assert_eq!(
            WorldCommand::parse("timeline a\u{7} 1733443200"),
            Err(WorldCommandError::MalformedNumber)
        );
        // A limit that is not a number, not in 1..=512 or not whole refuses.
        assert_eq!(
            WorldCommand::parse("nearby 52.5 13.4 50 abc"),
            Err(WorldCommandError::MalformedNumber)
        );
        assert_eq!(
            WorldCommand::parse("nearby 52.5 13.4 50 0"),
            Err(WorldCommandError::OutOfRange)
        );
        assert_eq!(
            WorldCommand::parse("nearby 52.5 13.4 50 513"),
            Err(WorldCommandError::OutOfRange)
        );
        assert_eq!(
            WorldCommand::parse("nearby 52.5 13.4 50 1.5"),
            Err(WorldCommandError::OutOfRange)
        );
    }
}
