use cpal::SupportedInputConfigs;

pub struct AudioConfig {
  pub config: cpal::SupportedStreamConfig,
  pub sample_rate: u32,
}

pub fn select_preferred_audio_config(
  supported_configs: SupportedInputConfigs,
  preferred_rates: &[u32],
) -> Option<AudioConfig> {
  let configs: Vec<_> = supported_configs.collect();
  for &rate in preferred_rates {
    if let Some(config_range) = configs.iter().find(|c| {
      let min = c.min_sample_rate();
      let max = c.max_sample_rate();
      rate >= min && rate <= max
    }) {
      if let Some(config) = config_range.clone().try_with_sample_rate(rate) {
        return Some(AudioConfig {
          config,
          sample_rate: rate,
        });
      }
    }
  }
  let first = configs.into_iter().next()?;
  let config = first.with_max_sample_rate();
  Some(AudioConfig {
    sample_rate: config.sample_rate(),
    config,
  })
}
