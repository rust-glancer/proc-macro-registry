pub mod owner {
    smartdeploy_sdk::core_riff!();
}

pub mod development {
    smartdeploy_sdk::dev_deploy!();
}

pub fn contract_types(_: owner::Contract__, _: development::DevDeploy__) {}
