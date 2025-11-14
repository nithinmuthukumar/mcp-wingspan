use anyhow::Context;
use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize};

// ========== General Rulings Schema ==========
/// A general ruling entry
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct GeneralRuling {
    pub name: String,
    pub text: String,
    pub source: String,
}

/// Map of general rulings (keyed by string IDs)
pub type GeneralRulings = std::collections::HashMap<String, GeneralRuling>;

// ========== Bonus Card Schema ==========
/// A ruling for a bonus card
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BonusRuling {
    pub text: String,
    pub source: String,
}

/// A bonus card entry
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BonusCard {
    pub id: u32,
    pub bonus_card: String,
    pub set: String,
    pub automa: bool,
    pub condition: String,
    pub explanatory_text: Option<String>,
    pub victory_points: String,
    pub percentage: Option<f64>,
    pub note: Option<String>,
    pub vp_average: f64,
    pub rulings: Vec<BonusRuling>,
}

/// Array of bonus cards
pub type BonusCards = Vec<BonusCard>;

// ========== Goal Schema ==========
/// A goal entry
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Goal {
    pub goal: String,
    pub set: String,
    pub score_1: String,
    pub score_2: String,
    pub score_3: String,
    pub score_4: String,
    pub reverse: Option<String>,
    pub id: u32,
}

/// Array of goals
pub type Goals = Vec<Goal>;

// ========== Bird Card Schema ==========
/// An additional ruling for a bird card
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct AdditionalRuling {
    pub text: String,
    pub source: String,
}
#[derive(Debug, Serialize, Deserialize, JsonSchema, Clone, Copy)]
pub enum BeakDirection {
    #[serde(rename = "L", alias = "LL")]
    Left,
    #[serde(rename = "R")]
    Right,
    #[serde(rename = "N", alias = "LR")]
    Forward,
}
#[derive(Debug, Deserialize, Serialize, JsonSchema, Clone)]
#[serde(untagged)]
pub enum Wingspan {
    Flightless(String),
    Value(i32),
}
/// A bird card entry (from master.json)
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct BirdCard {
    pub common_name: String,
    pub scientific_name: String,
    pub set: String,
    pub color: String,
    pub power_text: Option<String>,
    pub predator: bool,
    pub flocking: bool,
    pub bonus_card: bool,
    pub victory_points: f64,
    pub nest_type: String,
    pub egg_limit: f64,
    pub wingspan: Wingspan,
    pub forest: bool,
    pub grassland: bool,
    pub wetland: bool,
    pub invertebrate: f64,
    pub seed: f64,
    pub fish: f64,
    pub fruit: f64,
    pub rodent: f64,
    pub nectar: f64,
    pub wild_food: f64,
    pub food_cost: bool,
    pub total_food_cost: f64,
    pub beak_direction: BeakDirection,
    pub swift_start: bool,
    pub automa_ban: bool,
    pub flavor_text: Option<String>,
    pub north_america: bool,
    pub central_america: bool,
    pub south_america: bool,
    pub europe: bool,
    pub asia: bool,
    pub africa: bool,
    pub oceania: bool,
    pub fan_art_pack: bool,
    pub fan_art_flavor_text: Option<String>,
    pub fan_art_beak_direction: Option<String>,
    pub anatomist: bool,
    pub cartographer: bool,
    pub historian: bool,
    pub photographer: bool,
    pub backyard_birder: bool,
    pub bird_bander: bool,
    pub bird_counter: bool,
    pub bird_feeder: bool,
    pub diet_specialist: bool,
    pub enclosure_builder: bool,
    pub endangered_species_protector: bool,
    pub falconer: bool,
    pub fishery_manager: bool,
    pub food_web_expert: bool,
    pub forester: bool,
    pub large_bird_specialist: bool,
    pub nest_box_builder: bool,
    pub omnivore_expert: bool,
    pub passerine_specialist: bool,
    pub platform_builder: bool,
    pub prairie_manager: bool,
    pub rodentologist: bool,
    pub small_clutch_specialist: bool,
    pub viticulturalist: bool,
    pub wetland_scientist: bool,
    pub wildlife_gardener: bool,
    pub id: u32,
    pub native_name: Option<String>,
    pub note: Option<String>,
    pub rulings: Vec<serde_json::Value>,
    #[serde(rename = "additionalrulings")]
    pub additional_rulings: Vec<AdditionalRuling>,
}

/// Array of bird cards
pub type BirdCards = Vec<BirdCard>;

// ========== Bird Probabilities Schema ==========
/// A probability value that can be either a number or a string (e.g., "1 in 243")
#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
#[serde(untagged)]
pub enum ProbabilityValue {
    Number(f64),
    String(String),
}

impl<'de> Deserialize<'de> for ProbabilityValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct ProbabilityValueVisitor;

        impl<'de> serde::de::Visitor<'de> for ProbabilityValueVisitor {
            type Value = ProbabilityValue;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a number or a string")
            }

            fn visit_f64<E>(self, value: f64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(ProbabilityValue::Number(value))
            }

            fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(ProbabilityValue::Number(value as f64))
            }

            fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(ProbabilityValue::Number(value as f64))
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(ProbabilityValue::String(value.to_string()))
            }

            fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(ProbabilityValue::String(value))
            }
        }

        deserializer.deserialize_any(ProbabilityValueVisitor)
    }
}

/// A flexible outcome entry in a probability table
/// Can contain various keys like "dice", "cards", "eggs", "n", "has_invertebrate", etc.
/// Values can be numbers, strings, or booleans
#[derive(Debug, Clone, schemars::JsonSchema)]
pub struct ProbabilityOutcome {
    /// Additional data fields (everything except probability)
    pub data: serde_json::Map<String, serde_json::Value>,

    /// The probability value (always present)
    pub probability: ProbabilityValue,
}

impl Serialize for ProbabilityOutcome {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(self.data.len() + 1))?;

        // Serialize all data fields first
        for (key, value) in &self.data {
            map.serialize_entry(key, value)?;
        }

        // Then serialize probability
        map.serialize_entry("probability", &self.probability)?;
        map.end()
    }
}

impl<'de> Deserialize<'de> for ProbabilityOutcome {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let mut map = serde_json::Map::<String, serde_json::Value>::deserialize(deserializer)?;

        // Extract probability field
        let probability_value = map
            .remove("probability")
            .ok_or_else(|| serde::de::Error::missing_field("probability"))
            .and_then(|v| {
                // Deserialize the value into ProbabilityValue
                serde_json::from_value(v).map_err(|e| {
                    serde::de::Error::custom(format!("Failed to deserialize probability: {}", e))
                })
            })?;

        Ok(ProbabilityOutcome {
            data: map,
            probability: probability_value,
        })
    }
}

/// A probability table with outcomes
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ProbabilityTable {
    pub description: String,
    pub outcomes: Vec<ProbabilityOutcome>,
}

/// Metadata for bird probabilities
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BirdProbabilitiesMetadata {
    pub description: String,
    pub version: String,
    pub last_updated: String,
    pub note: String,
}

/// A single bird's probability data
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BirdProbability {
    pub common_name: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub probability_formula: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_value: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub probability_table: Option<ProbabilityTable>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub probability_notes: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Map of bird probabilities (keyed by snake_case bird names)
pub type BirdProbabilitiesMap = std::collections::HashMap<String, BirdProbability>;

/// Dice probabilities for single die
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct SingleDieProbabilities {
    pub invertebrate: f64,
    pub seed: f64,
    pub fish: f64,
    pub fruit: f64,
    pub rodent: f64,
    pub nectar: f64,
}

/// Birdfeeder reset expected values
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BirdfeederResetProbabilities {
    pub expected_invertebrate: f64,
    pub expected_seed: f64,
    pub expected_fish: f64,
    pub expected_fruit: f64,
    pub expected_rodent: f64,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_specific_resource: Option<String>,
}

/// Dice probabilities structure
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct DiceProbabilities {
    pub single_die: SingleDieProbabilities,
    pub birdfeeder_reset: BirdfeederResetProbabilities,
}

/// Wingspan threshold probabilities
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct WingspanThresholds {
    pub under_40cm: f64,
    pub under_50cm: f64,
    pub under_65cm: f64,
    pub under_75cm: f64,
    pub under_100cm: f64,
    pub under_110cm: f64,
}

/// General probabilities structure
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct GeneralProbabilities {
    pub dice_probabilities: DiceProbabilities,
    pub wingspan_thresholds: WingspanThresholds,
}

/// Complete bird probabilities data structure
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BirdProbabilities {
    pub metadata: BirdProbabilitiesMetadata,
    pub birds: BirdProbabilitiesMap,
    pub general_probabilities: GeneralProbabilities,
}

// ========== Combined Schema ==========
/// Complete Wingspan data structure
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct WingspanData {
    pub general_rulings: GeneralRulings,
    pub bonus_cards: BonusCards,
    pub goals: Goals,
    pub bird_cards: BirdCards,
}

impl WingspanData {
    /// Load WingspanData from JSON files in the data directory
    ///
    /// # Arguments
    ///
    /// * `data_dir` - Path to the directory containing the JSON files
    ///
    /// # Errors
    ///
    /// Returns an error if any file cannot be read or parsed
    pub fn from_json_files<P: AsRef<std::path::Path>>(data_dir: P) -> anyhow::Result<Self> {
        let data_dir = data_dir.as_ref();

        // Load general.json (HashMap) - still from original location
        let general_path = data_dir.join("general.json");
        let general_content = std::fs::read_to_string(&general_path)
            .with_context(|| format!("Failed to read {}", general_path.display()))?;
        let general_rulings: GeneralRulings = serde_json::from_str(&general_content)
            .with_context(|| format!("Failed to parse {}", general_path.display()))?;

        // Load normalized files from data_normalized directory
        let normalized_dir = data_dir.join("data_normalized");

        // Load bonus.json (array)
        let bonus_path = normalized_dir.join("bonus.json");
        let bonus_content = std::fs::read_to_string(&bonus_path)
            .with_context(|| format!("Failed to read {}", bonus_path.display()))?;
        let bonus_cards: BonusCards = serde_json::from_str(&bonus_content)
            .with_context(|| format!("Failed to parse {}", bonus_path.display()))?;

        // Load goals.json (array)
        let goals_path = normalized_dir.join("goals.json");
        let goals_content = std::fs::read_to_string(&goals_path)
            .with_context(|| format!("Failed to read {}", goals_path.display()))?;
        let goals: Goals = serde_json::from_str(&goals_content)
            .with_context(|| format!("Failed to parse {}", goals_path.display()))?;

        // Load master.json (array)
        let master_path = normalized_dir.join("master.json");
        let master_content = std::fs::read_to_string(&master_path)
            .with_context(|| format!("Failed to read {}", master_path.display()))?;
        let bird_cards: BirdCards = serde_json::from_str(&master_content)
            .with_context(|| format!("Failed to parse {}", master_path.display()))?;

        Ok(Self {
            general_rulings,
            bonus_cards,
            goals,
            bird_cards,
        })
    }
}
