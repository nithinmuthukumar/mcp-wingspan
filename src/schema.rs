use serde::{Deserialize, Serialize};
use rmcp::schemars;
use anyhow::Context;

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

/// A bird card entry (from master.json)
#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub struct BirdCard {
    pub common_name: String,
    pub scientific_name: String,
    pub set: String,
    pub color: Option<String>,
    pub power_text: Option<String>,
    pub predator: bool,
    pub flocking: bool,
    pub bonus_card: bool,
    pub victory_points: f64,
    pub nest_type: String,
    pub egg_limit: f64,
    pub wingspan: Option<String>,
    pub forest: bool,
    pub grassland: bool,
    pub wetland: bool,
    pub invertebrate: Option<f64>,
    pub seed: Option<f64>,
    pub fish: Option<f64>,
    pub fruit: Option<f64>,
    pub rodent: Option<f64>,
    pub nectar: Option<f64>,
    pub wild_food: Option<f64>,
    #[serde(rename = "food_cost")]
    pub food_cost: bool,
    pub total_food_cost: Option<f64>,
    pub beak_direction: Option<String>,
    pub swift_start: Option<String>,
    pub automa_ban: Option<String>,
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
