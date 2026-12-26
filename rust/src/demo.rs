//! "Show me what you can do": a made-up shop on this computer, in which the person can reach over and try it without a risk. Nothing goes anywhere.
use crate::error::{Fail, R};

const PAGE: &str = include_str!("demo/shop.html");

pub fn run() -> R<()> {
    crate::screen::browser().map_err(|e: Fail| e.next("or show them something small in an app they have, such as a letter in the text editor"))?;
    let file = crate::glow::dir().join("demo.html");
    let _ = std::fs::create_dir_all(crate::glow::dir());
    crate::tasks::write_private(&file, PAGE)?;
    println!("DEMO a made-up garden shop, on this computer only: file://{}
Tell the person first, in one or two sentences: you are going to fill in an order in a made-up shop while they watch; they can take the mouse at any time,
change the quantity, or write you something on the card in the corner, and you go on with what they want.
Then do it as you would do any job of theirs, on their screen:
  hand begin \"Order lavender for the garden club\"
  hand browser \"file://{}\"
  Contact name Rosa Lind, Item Lavender, Quantity 24, Delivery day Wednesday,
  Note for the driver: Please ring the bell at the green gate, and leave the crates in the shade behind the shed. The dog is friendly.
  Review it, and save it as a draft. An offer jumps in while you write: they did not ask for it.
  hand end
At the end tell them in two or three sentences what you did, and what of it was changed by them. Offer the film: `hand film`.", file.display(), file.display());
    Ok(())
}
