// VoiceAssistant — forge-era thin shell
use forge::prelude::*;

fn main() {
    (&VoiceAssistantApp as &dyn ForgeApp).run().expect("forge app failed");
}

struct VoiceAssistantApp;
impl ForgeApp for VoiceAssistantApp {
    fn app_id(&self) -> &str { "com.tcs.voiceassistant" }
    fn app_name(&self) -> &str { "Voice Assistant" }
    fn schema_path(&self) -> &std::path::Path { std::path::Path::new("schema.json") }
}
