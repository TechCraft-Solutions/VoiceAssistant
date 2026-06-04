use crate::helpers::window::WindowInfo;

pub fn selectBestWindow<T: AsRef<str>>(windows: Vec<(u32, T)>) -> Option<u32> {
  if windows.is_empty() {
    return None;
  }

  let mut best = None;
  let mut bestScore = 0;

  for (id, title) in windows {
    let title = title.as_ref();
    let score = if title.len() > 3 && !title.to_lowercase().starts_with("window ") {
      title.len() as i32 + 10
    } else {
      title.len() as i32
    };

    if score > bestScore {
      best = Some(id);
      bestScore = score;
    }
  }

  best
}

pub fn selectBestWindowInfo(windows: Vec<WindowInfo>) -> Option<WindowInfo> {
  if windows.is_empty() {
    return None;
  }

  let mut best = None;
  let mut bestScore = 0;

  for window in windows {
    let score = if window.title.len() > 3 && !window.title.to_lowercase().starts_with("window ") {
      window.title.len() as i32 + 10
    } else {
      window.title.len() as i32
    };

    if score > bestScore {
      best = Some(window);
      bestScore = score;
    }
  }

  best
}
