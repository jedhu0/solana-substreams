use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ClaimCreatorTradingFeeParameters {
    pub max_base_amount: u64,
    pub max_quote_amount: u64,
}

#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ClaimTradingFeeParameters {
    pub max_amount_a: u64,
    pub max_amount_b: u64,
}

#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct ConfigParameters {
    pub pool_fees: PoolFeeParameters,
    pub collect_fee_mode: u8,
    pub migration_option: u8,
    pub activation_type: u8,
    pub token_type: u8,
    pub token_decimal: u8,
    pub partner_lp_percentage: u8,
    pub partner_locked_lp_percentage: u8,
    pub creator_lp_percentage: u8,
    pub creator_locked_lp_percentage: u8,
    pub migration_quote_threshold: u64,
    pub sqrt_start_price: u128,
    pub locked_vesting: LockedVestingParams,
    pub migration_fee_option: u8,
    pub token_supply: Option<TokenSupplyParams>,
    pub creator_trading_fee_percentage: u8,
    pub token_update_authority: u8,
    pub migration_fee: MigrationFee,
    pub migrated_pool_fee: MigratedPoolFee,
    pub padding: [u64; 7],
    pub curve: Vec<LiquidityDistributionParameters>,
}

#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct PoolFeeParameters {
    pub base_fee: BaseFeeParameters,
    pub dynamic_fee: Option<DynamicFeeParameters>,
}

#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct BaseFeeParameters {
    pub cliff_fee_numerator: u64,
    pub first_factor: u16,
    pub second_factor: u64,
    pub third_factor: u64,
    pub base_fee_mode: u8,
}

#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct DynamicFeeParameters {
    pub bin_step: u16,
    pub bin_step_u128: u128,
    pub filter_period: u16,
    pub decay_period: u16,
    pub reduction_factor: u16,
    pub max_volatility_accumulator: u32,
    pub variable_fee_control: u32,
}

#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct LockedVestingParams {
    pub amount_per_period: u64,
    pub cliff_duration_from_migration_time: u64,
    pub frequency: u64,
    pub number_of_period: u64,
    pub cliff_unlock_amount: u64,
}

#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct TokenSupplyParams {
    pub pre_migration_token_supply: u64,
    pub post_migration_token_supply: u64,
}

#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct MigrationFee {
    pub fee_percentage: u8,
    pub creator_fee_percentage: u8,
}

#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct MigratedPoolFee {
    pub collect_fee_mode: u8,
    pub dynamic_fee: u8,
    pub pool_fee_bps: u16,
}

#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct LiquidityDistributionParameters {
    pub sqrt_price: u128,
    pub liquidity: u128,
}

#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct CreatePartnerMetadataParameters {
    pub padding: [[u8; 32]; 3],
    pub name: String,
    pub website: String,
    pub logo: String,
}

#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct CreateVirtualPoolMetadataParameters {
    pub padding: [[u8; 32]; 3],
    pub name: String,
    pub website: String,
    pub logo: String,
}

#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct InitializePoolParameters {
    pub name: String,
    pub symbol: String,
    pub uri: String,
}

#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct SwapParameters {
    pub amount_in: u64,
    pub minimum_amount_out: u64,
}

#[derive(BorshDeserialize, BorshSerialize, Debug, PartialEq)]
pub struct WithdrawMigrationFeeParameters {
    pub flag: u8,
}

#[derive(Debug, PartialEq)]
pub enum MeteoraInstruction {
    ClaimCreatorTradingFee(ClaimCreatorTradingFeeParameters),
    ClaimProtocolFee,
    ClaimTradingFee(ClaimTradingFeeParameters),
    CloseClaimFeeOperator,
    CreateClaimFeeOperator,
    CreateConfig(ConfigParameters),
    CreateLocker,
    CreatePartnerMetadata(CreatePartnerMetadataParameters),
    CreateVirtualPoolMetadata(CreateVirtualPoolMetadataParameters),
    CreatorWithdrawSurplus,
    InitializeVirtualPoolWithSplToken(InitializePoolParameters),
    InitializeVirtualPoolWithToken2022(InitializePoolParameters),
    MigrateMeteoraDamm,
    MigrateMeteoraDammClaimLpToken,
    MigrateMeteoraDammLockLpToken,
    MigrationDammV2,
    MigrationDammV2CreateMetadata,
    MigrationMeteoraDammCreateMetadata,
    PartnerWithdrawSurplus,
    ProtocolWithdrawSurplus,
    Swap(SwapParameters),
    TransferPoolCreator,
    WithdrawLeftover,
    WithdrawMigrationFee(WithdrawMigrationFeeParameters),
}

pub fn unpack_instruction(data: &[u8]) -> Result<MeteoraInstruction, &'static str> {
    let (discriminator, rest) = data.split_at(8);
    match discriminator {
        // global:claim_creator_trading_fee
        [82, 220, 250, 189, 3, 85, 107, 45] => {
            let params = ClaimCreatorTradingFeeParameters::try_from_slice(rest).map_err(|_| "Invalid claim_creator_trading_fee data")?;
            Ok(MeteoraInstruction::ClaimCreatorTradingFee(params))
        }
        // global:claim_protocol_fee
        [165, 228, 133, 48, 99, 249, 255, 33] => Ok(MeteoraInstruction::ClaimProtocolFee),
        // global:claim_trading_fee
        [8, 236, 89, 49, 152, 125, 177, 81] => {
            let params = ClaimTradingFeeParameters::try_from_slice(rest).map_err(|_| "Invalid claim_trading_fee data")?;
            Ok(MeteoraInstruction::ClaimTradingFee(params))
        }
        // global:close_claim_fee_operator
        [38, 134, 82, 216, 95, 124, 17, 99] => Ok(MeteoraInstruction::CloseClaimFeeOperator),
        // global:create_claim_fee_operator
        [169, 62, 207, 107, 58, 187, 162, 109] => Ok(MeteoraInstruction::CreateClaimFeeOperator),
        // global:create_config
        [201, 207, 243, 114, 75, 111, 47, 189] => {
            let params = ConfigParameters::try_from_slice(rest).map_err(|_| "Invalid create_config data")?;
            Ok(MeteoraInstruction::CreateConfig(params))
        }
        // global:create_locker
        [167, 90, 137, 154, 75, 47, 17, 84] => Ok(MeteoraInstruction::CreateLocker),
        // global:create_partner_metadata
        [192, 168, 234, 191, 188, 226, 227, 255] => {
            let params = CreatePartnerMetadataParameters::try_from_slice(rest).map_err(|_| "Invalid create_partner_metadata data")?;
            Ok(MeteoraInstruction::CreatePartnerMetadata(params))
        }
        // global:create_virtual_pool_metadata
        [45, 97, 187, 103, 254, 109, 124, 134] => {
            let params = CreateVirtualPoolMetadataParameters::try_from_slice(rest).map_err(|_| "Invalid create_virtual_pool_metadata data")?;
            Ok(MeteoraInstruction::CreateVirtualPoolMetadata(params))
        }
        // global:creator_withdraw_surplus
        [165, 3, 137, 7, 28, 134, 76, 80] => Ok(MeteoraInstruction::CreatorWithdrawSurplus),
        // global:initialize_virtual_pool_with_spl_token
        [140, 85, 215, 176, 102, 54, 104, 79] => {
            let params = InitializePoolParameters::try_from_slice(rest).map_err(|_| "Invalid initialize_virtual_pool_with_spl_token data")?;
            Ok(MeteoraInstruction::InitializeVirtualPoolWithSplToken(params))
        }
        // global:initialize_virtual_pool_with_token2022
        [169, 118, 51, 78, 145, 110, 220, 155] => {
            let params = InitializePoolParameters::try_from_slice(rest).map_err(|_| "Invalid initialize_virtual_pool_with_token2022 data")?;
            Ok(MeteoraInstruction::InitializeVirtualPoolWithToken2022(params))
        }
        // global:migrate_meteora_damm
        [27, 1, 48, 22, 180, 63, 118, 217] => Ok(MeteoraInstruction::MigrateMeteoraDamm),
        // global:migrate_meteora_damm_claim_lp_token
        [139, 133, 2, 30, 91, 145, 127, 154] => Ok(MeteoraInstruction::MigrateMeteoraDammClaimLpToken),
        // global:migrate_meteora_damm_lock_lp_token
        [177, 55, 238, 157, 251, 88, 165, 42] => Ok(MeteoraInstruction::MigrateMeteoraDammLockLpToken),
        // global:migration_damm_v2
        [156, 169, 230, 103, 53, 228, 80, 64] => Ok(MeteoraInstruction::MigrationDammV2),
        // global:migration_damm_v2_create_metadata
        [109, 189, 19, 36, 195, 183, 222, 82] => Ok(MeteoraInstruction::MigrationDammV2CreateMetadata),
        // global:migration_meteora_damm_create_metadata
        [47, 94, 126, 115, 221, 226, 194, 133] => Ok(MeteoraInstruction::MigrationMeteoraDammCreateMetadata),
        // global:partner_withdraw_surplus
        [168, 173, 72, 100, 201, 98, 38, 92] => Ok(MeteoraInstruction::PartnerWithdrawSurplus),
        // global:protocol_withdraw_surplus
        [54, 136, 225, 138, 172, 182, 214, 167] => Ok(MeteoraInstruction::ProtocolWithdrawSurplus),
        // global:swap
        [248, 198, 158, 145, 225, 117, 135, 200] => {
            let params = SwapParameters::try_from_slice(rest).map_err(|_| "Invalid swap data")?;
            Ok(MeteoraInstruction::Swap(params))
        }
        // global:transfer_pool_creator
        [20, 7, 169, 33, 58, 147, 166, 33] => Ok(MeteoraInstruction::TransferPoolCreator),
        // global:withdraw_leftover
        [20, 198, 202, 237, 235, 243, 183, 66] => Ok(MeteoraInstruction::WithdrawLeftover),
        // global:withdraw_migration_fee
        [237, 142, 45, 23, 129, 6, 222, 162] => {
            let params = WithdrawMigrationFeeParameters::try_from_slice(rest).map_err(|_| "Invalid withdraw_migration_fee data")?;
            Ok(MeteoraInstruction::WithdrawMigrationFee(params))
        }
        _ => Err("Unknown instruction"),
    }
}
