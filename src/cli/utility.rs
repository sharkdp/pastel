use pastel::named::{named_colors, ColorNameList, NamedColor};
use pastel::Color;

/// Returns a list of named colors from the given lists, sorted by the
/// perceived distance to the given color
pub fn similar_colors(color: &Color, lists: &[ColorNameList]) -> Vec<&'static NamedColor> {
    let mut colors: Vec<&NamedColor> = named_colors(lists);
    colors.sort_by_key(|nc| (1000.0 * nc.color.distance_delta_e_ciede2000(color)) as i32);
    colors.dedup_by(|n1, n2| n1.color == n2.color);
    colors
}
