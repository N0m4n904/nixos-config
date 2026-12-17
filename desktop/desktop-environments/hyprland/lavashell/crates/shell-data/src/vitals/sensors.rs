// SPDX-License-Identifier: GPL-3.0-only
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const HWMON: &str = "/sys/class/hwmon";

pub struct SensorPreference {
    pub chip: &'static str,
    pub label: SensorLabel,
}

pub enum SensorLabel {
    Named(&'static str),
    FirstOfChip,
}

// hwmon numbering changes across boots, so sensors are picked by chip and label in
// order of preference, the way the GNOME Vitals extension finds them.
pub const CPU: &[SensorPreference] = &[
    SensorPreference {
        chip: "k10temp",
        label: SensorLabel::Named("Tctl"),
    },
    SensorPreference {
        chip: "zenpower",
        label: SensorLabel::Named("Tdie"),
    },
    SensorPreference {
        chip: "coretemp",
        label: SensorLabel::Named("Package id 0"),
    },
    SensorPreference {
        chip: "k10temp",
        label: SensorLabel::FirstOfChip,
    },
    SensorPreference {
        chip: "coretemp",
        label: SensorLabel::FirstOfChip,
    },
];

pub const GPU: &[SensorPreference] = &[
    SensorPreference {
        chip: "amdgpu",
        label: SensorLabel::Named("junction"),
    },
    SensorPreference {
        chip: "amdgpu",
        label: SensorLabel::Named("edge"),
    },
    SensorPreference {
        chip: "amdgpu",
        label: SensorLabel::FirstOfChip,
    },
    SensorPreference {
        chip: "nvidia",
        label: SensorLabel::FirstOfChip,
    },
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sensor {
    pub chip: String,
    pub label: Option<String>,
    pub input: PathBuf,
}

pub fn discover() -> io::Result<Vec<Sensor>> {
    let mut chips = sorted_entries(Path::new(HWMON))?;
    chips.retain(|chip| chip.join("name").exists());
    Ok(chips.iter().flat_map(|chip| sensors_of(chip)).collect())
}

pub fn pick<'sensors>(
    sensors: &'sensors [Sensor],
    preferences: &[SensorPreference],
) -> Option<&'sensors Sensor> {
    preferences.iter().find_map(|preference| {
        sensors.iter().find(|sensor| {
            sensor.chip == preference.chip
                && match preference.label {
                    SensorLabel::Named(label) => sensor.label.as_deref() == Some(label),
                    SensorLabel::FirstOfChip => true,
                }
        })
    })
}

fn sensors_of(chip: &Path) -> Vec<Sensor> {
    let Ok(name) = fs::read_to_string(chip.join("name")) else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(chip) else {
        return Vec::new();
    };
    let mut inputs: Vec<(u32, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let file = entry.file_name();
            let index = file
                .to_str()?
                .strip_prefix("temp")?
                .strip_suffix("_input")?;
            Some((index.parse().ok()?, entry.path()))
        })
        .collect();
    inputs.sort_unstable_by_key(|(index, _)| *index);
    inputs
        .into_iter()
        .map(|(index, input)| Sensor {
            chip: name.trim().to_owned(),
            label: fs::read_to_string(chip.join(format!("temp{index}_label")))
                .ok()
                .map(|label| label.trim().to_owned()),
            input,
        })
        .collect()
}

fn sorted_entries(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let mut entries = fs::read_dir(directory)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<io::Result<Vec<_>>>()?;
    entries.sort();
    Ok(entries)
}
