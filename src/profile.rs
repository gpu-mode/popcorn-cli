use anyhow::{anyhow, Result};

#[derive(clap::Args, Debug, Default, Clone)]
pub struct ProfileOptions {
    /// Profile benchmarks[N] when using --profile-brev; omit to profile all benchmark shapes.
    #[arg(long)]
    pub benchmark_index: Option<usize>,
    /// Capture only matching NCU kernel names when using --profile-brev (supports regex: expressions).
    #[arg(long)]
    pub ncu_kernel_name: Option<String>,
    /// How NCU interprets kernel names when using --profile-brev.
    #[arg(long, value_parser = ["function", "demangled", "mangled"])]
    pub ncu_kernel_name_base: Option<String>,
    /// Maximum matching kernel launches to capture per benchmark when using --profile-brev (default: 10).
    #[arg(long)]
    pub ncu_launch_count: Option<usize>,
}

impl ProfileOptions {
    pub fn merge(self, fallback: Self) -> Self {
        Self {
            benchmark_index: self.benchmark_index.or(fallback.benchmark_index),
            ncu_kernel_name: self.ncu_kernel_name.or(fallback.ncu_kernel_name),
            ncu_kernel_name_base: self.ncu_kernel_name_base.or(fallback.ncu_kernel_name_base),
            ncu_launch_count: self.ncu_launch_count.or(fallback.ncu_launch_count),
        }
    }

    pub fn validate(&self, profile_brev: bool) -> Result<()> {
        if self.ncu_launch_count == Some(0) {
            return Err(anyhow!("--ncu-launch-count must be greater than zero"));
        }
        if (self.benchmark_index.is_some()
            || self.ncu_kernel_name.is_some()
            || self.ncu_kernel_name_base.is_some()
            || self.ncu_launch_count.is_some())
            && !profile_brev
        {
            return Err(anyhow!(
                "NCU capture options (--benchmark-index, --ncu-*) require --profile-brev"
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_profile_options_require_profile_brev() {
        let mut options = ProfileOptions {
            benchmark_index: Some(0),
            ..Default::default()
        };
        assert!(options.validate(false).is_err());
        assert!(options.validate(true).is_ok());
        options.ncu_launch_count = Some(0);
        assert!(options.validate(true).is_err());
    }
}
