use serde::{Deserialize, Serialize};

/// The level a set of smart labels belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SmartLabelScopeType {
    /// The organization's own definition, inherited by every inbox.
    Organization,
    /// A pod's definition.
    Pod,
    /// A single inbox's definition, the narrowest level.
    Inbox,
}

/// The level that defines a smart label.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmartLabelScope {
    /// Kind of level.
    #[serde(rename = "type")]
    pub scope_type: SmartLabelScopeType,
    /// Organization or pod id, or the inbox's address.
    pub id: String,
}

/// One smart label as the level defines it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SmartLabel {
    /// The label a match adds to the message, which is also the label's name
    /// (stored trimmed and lowercased; cannot be a system or hiding label).
    pub name: String,
    /// The yes/no question asked about each email the level receives, in plain
    /// language ("Is this an invoice or a receipt?").
    pub description: String,
    /// How sure the answer must be to add the label: a match is a score at or
    /// over this value (0 < threshold < 1; the API defaults to 0.7).
    pub threshold: f64,
}

/// One smart label a pod or inbox inherits from the levels above it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InheritedSmartLabel {
    /// Label name.
    pub name: String,
    /// The yes/no question, as the defining level wrote it.
    pub description: String,
    /// Match threshold, as the defining level set it.
    pub threshold: f64,
    /// The level that defines this smart label.
    pub scope: SmartLabelScope,
    /// `true` when a narrower level defines the same name, so that definition
    /// is used instead of this one.
    pub overridden: bool,
}

/// A smart label to define, as sent to `update_smart_labels`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SmartLabelInput {
    /// Label name (trimmed and lowercased by the API).
    pub name: String,
    /// The yes/no question asked about each email (1 to 1000 characters).
    pub description: String,
    /// Match threshold (0 < threshold < 1); omitted means the API's 0.7.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold: Option<f64>,
}

/// Request body for `update_smart_labels`: the complete set for the level,
/// which replaces the current one (at most 12, no repeated names; an empty
/// list defines none).
#[derive(Clone, Debug, Default, Serialize)]
pub struct UpdateSmartLabels {
    /// The full set of smart labels for this level.
    pub smart_labels: Vec<SmartLabelInput>,
}

/// A level's smart labels, as returned by `get_smart_labels`,
/// `update_smart_labels`, and `delete_smart_labels`.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct SmartLabelsConfig {
    /// The level these smart labels belong to.
    #[serde(default)]
    pub scope: Option<SmartLabelScope>,
    /// The smart labels this level defines (empty when it defines none).
    #[serde(default)]
    pub smart_labels: Vec<SmartLabel>,
    /// What a pod or inbox inherits from the levels above, narrowest first
    /// (get only; empty at the organization scope).
    #[serde(default)]
    pub inherited: Vec<InheritedSmartLabel>,
    /// When this level's smart labels were first saved (get only; absent when
    /// it has never saved any).
    #[serde(default)]
    pub created_at: Option<String>,
    /// When this level's smart labels were last saved (absent on get when it
    /// has never saved any).
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// One smart label's score on a received message, with the threshold it was
/// held to. A score at or over its threshold added the label to the message.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SmartLabelScore {
    /// Name of the smart label.
    pub smart_label: String,
    /// The level whose definition was asked (the narrowest level that defines
    /// the name).
    pub scope: SmartLabelScopeType,
    /// How likely the answer to the question is yes, from 0 to 1.
    pub score: f64,
    /// The smart label's threshold when it was asked.
    pub threshold: f64,
}
