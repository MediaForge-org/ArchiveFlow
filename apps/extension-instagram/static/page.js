// Loads the Rust code of popup and status page.
import init, { show_status } from "./extension.js";

await init();
show_status();
