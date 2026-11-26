// forge-thin-shell: the app is JSON; the library boots it.
fn main() {
  forge::start("com.tcs.voiceassistant").expect("forge app failed");
}
