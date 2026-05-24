use crate::reth_exex::{ExExNotification, ExExContext};
use crate::reth_primitives::{SealedBlock, BlockBody};
use std::sync::Arc;
use tokio::sync::mpsc;

/// Engine API हैंडलर जो Reth ExEx को कमांड भेजता है
pub struct EngineApiHandler {
    /// ExEx नोटिफिकेशन भेजने के लिए चैनल
    sender: mpsc::UnboundedSender<EngineCommand>,
}

/// कमांड जो हम ExEx को भेज सकते हैं
pub enum EngineCommand {
    NewPayload(SealedBlock),
    ForkChoiceUpdated,
}

impl EngineApiHandler {
    pub fn new(sender: mpsc::UnboundedSender<EngineCommand>) -> Self {
        Self { sender }
    }

    /// नए एग्ज़ीक्यूशन पेलोड (ब्लॉक) को प्रोसेस करने के लिए ExEx को भेजें
    pub async fn engine_new_payload(&self, block: SealedBlock) -> eyre::Result<()> {
        self.sender
            .send(EngineCommand::NewPayload(block))
            .map_err(|e| eyre::eyre!("Failed to send NewPayload: {}", e))
    }

    /// फोर्क चॉइस अपडेट ExEx को भेजें
    pub async fn engine_forkchoice_update(&self) -> eyre::Result<()> {
        self.sender
            .send(EngineCommand::ForkChoiceUpdated)
            .map_err(|e| eyre::eyre!("Failed to send ForkChoiceUpdated: {}", e))
    }
}
