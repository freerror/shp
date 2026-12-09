use std::process::Command;

struct Pane<'a> {
    id: &'a str,
    left: u32,
    top: u32,
    width: u32,
    height: u32,
}

const FORMAT: &str =
    "#{pane_id} #{pane_left} #{pane_top} #{pane_width} #{pane_height} #{@shp_picker}";

fn next_split<'a>(listing: &'a str, picker: &str) -> Option<(&'a str, &'static str)> {
    let panes: Vec<_> = listing
        .lines()
        .filter_map(|line| {
            let mut f = line.split_whitespace();
            let p = Pane {
                id: f.next()?,
                left: f.next()?.parse().ok()?,
                top: f.next()?.parse().ok()?,
                width: f.next()?.parse().ok()?,
                height: f.next()?.parse().ok()?,
            };
            (p.id == picker || f.next() == Some(picker)).then_some(p)
        })
        .collect();
    let p = panes
        .iter()
        .max_by_key(|p| (u64::from(p.width) * u64::from(p.height), p.id != picker))?;
    // Compare fractions of the managed region, not raw terminal columns to rows.
    let width =
        panes.iter().map(|p| p.left + p.width).max()? - panes.iter().map(|p| p.left).min()?;
    let height =
        panes.iter().map(|p| p.top + p.height).max()? - panes.iter().map(|p| p.top).min()?;
    let horizontal =
        u64::from(p.width) * u64::from(height) >= u64::from(p.height) * u64::from(width);
    Some((p.id, if horizontal { "-h" } else { "-v" }))
}

pub fn split(picker: &str, bin: &str, name: &str) {
    let tmux = |args: &[&str]| Command::new("tmux").args(args).output();
    let Ok(list) = tmux(&["list-panes", "-t", picker, "-F", FORMAT]) else {
        return;
    };
    let listing = String::from_utf8_lossy(&list.stdout);
    let Some((target, axis)) = next_split(&listing, picker) else {
        return;
    };
    let Ok(new) = tmux(&[
        "split-window",
        axis,
        "-P",
        "-F",
        "#{pane_id}",
        "-t",
        target,
        "--",
        bin,
        name,
    ]) else {
        return;
    };
    if new.status.success() {
        let id = String::from_utf8_lossy(&new.stdout);
        let _ = tmux(&["set-option", "-p", "-t", id.trim(), "@shp_picker", picker]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows_a_grid_without_splitting_unrelated_panes() {
        let other = "%8 121 0 200 100 %7\n";
        let initial = format!("{other}%0 0 0 121 41\n");
        assert_eq!(next_split(&initial, "%0"), Some(("%0", "-h")));
        let columns = format!("{other}%0 0 0 60 41\n%1 61 0 60 41 %0\n");
        assert_eq!(next_split(&columns, "%0"), Some(("%1", "-v")));
        let three = format!("{other}%0 0 0 60 41\n%1 61 0 60 20 %0\n%2 61 21 60 20 %0\n");
        assert_eq!(next_split(&three, "%0"), Some(("%0", "-v")));
    }
}
