mod reth_exex;
mod reth_primitives;
mod engine_api;

use engine_api::{EngineApiHandler, EngineCommand};
use reth_primitives::SealedBlock;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> eyre::Result<()> {
    println!("Starting Reth ExEx POC with Engine API integration...");

    // 2. ExEx के अंदर (जहाँ आपने install_exex किया है)
    let (tx, mut rx) = mpsc::unbounded_channel();

    // EngineApiHandler को tx पास करें
    let handler = EngineApiHandler::new(tx);

    // ExEx लूप को बैकग्राउंड में चलाएँ
    tokio::spawn(async move {
        while let Some(cmd) = rx.recv().await {
            match cmd {
                EngineCommand::NewPayload(_block) => {
                    // block को Reth के executor को भेजें
                    println!("🔵 Processing new payload via Engine API");
                }
                EngineCommand::ForkChoiceUpdated => {
                    // Reth को बताएँ कि यही कैनॉनिकल चेन है
                    println!("🟢 Fork choice updated");
                }
            }
        }
    });

    // 3. main.rs (या जहाँ कंसेंसस लूप है) में इंटीग्रेशन
    // मान लें कंसेंसस ब्लॉक बनने के बाद
    println!("Building new beacon block...");
    let sealed_block = SealedBlock {};

    // पहले newPayload
    handler.engine_new_payload(sealed_block).await?;

    // फिर forkchoiceUpdated
    handler.engine_forkchoice_update().await?;

    println!("Demo completed successfully.");
    Ok(())
}
