use crate::commands::prelude::*;
use pastel::ansi::Style;

pub struct ShowCommand;

impl ColorCommand for ShowCommand {
    fn run(
        &self,
        out: &mut Output,
        matches: &ArgMatches,
        config: &Config,
        color: &Color,
    ) -> Result<()> {
        if matches.get_flag("compact") {
            let mut style = Style::default();
            style.foreground(&color.text_color()).on(color);
            writeln!(
                out.handle,
                "{}",
                config.brush.paint(color.to_rgb_hex_string(true), style)
            )?;
            Ok(())
        } else {
            out.show_color(config, color)
        }
    }
}
