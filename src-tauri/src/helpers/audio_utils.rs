use cpal::SupportedInputConfigs;

pub struct AudioConfig {
  pub config: cpal::SupportedStreamConfig,
  pub sample_rate: u32,
}

pub fn select_preferred_audio_config<F>(
  supported_configs: SupportedInputConfigs,
  preferred_rates: &[u32],
  filter: F,
) -> Option<AudioConfig>
where
  F: Fn(&cpal::SupportedStreamConfigRange) -> bool,
{
  let configs: Vec<_> = supported_configs.collect();
  for &rate in preferred_rates {
    if let Some(config_range) = configs.iter().find(|c| {
      let min_sr = c.min_sample_rate();
      let max_sr = c.max_sample_rate();
      let min: u32 = min_sr.into();
      let max: u32 = max_sr.into();
      rate >= min && rate <= max && filter(c)
    }) {
      if let Some(config) = config_range.clone().try_with_sample_rate(rate) {
        return Some(AudioConfig {
          config,
          sample_rate: rate,
        });
      }
    }
  }
  configs.into_iter().find(|c| filter(c)).map(|c| {
    let config = c.with_max_sample_rate();
    let sr: u32 = config.sample_rate().into();
    AudioConfig {
      sample_rate: sr,
      config,
    }
  })
}
