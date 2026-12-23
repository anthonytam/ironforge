//! Shared models and deprecated resource paths. Import new models from
//! `world_of_warcraft::<resource>::types`. The shared `common` module stays here.
pub mod common;

// Rust follows a pub use to its original declaration when checking deprecation.
// Give old struct paths their own aliases so the new paths stay warning-free.
// Freeze this list at migration time and remove it in v1.0.0.
macro_rules! legacy_types {
    ($resource:ident, $note:literal, [$($(#[$attr:meta])* $model:ident),* $(,)?] $(, enum $variant_type:ident)?) => {
        #[deprecated(note = $note)]
        pub mod $resource {
            $( $(#[$attr])* pub type $model = crate::world_of_warcraft::$resource::types::$model;)*

            // A type alias would break imports such as AuctionTimeLeft::SHORT.
            // Preserve enum variant imports even though this re-export cannot warn.
            $(pub use crate::world_of_warcraft::$resource::types::$variant_type;)?
        }
    };
}

legacy_types!(
    achievements,
    "Use world_of_warcraft::achievements::types instead. This path will be removed in v1.0.0.",
    [
        Achievement,
        AchievementAsset,
        AchievementCategory,
        AchievementCategoryEntry,
        AchievementCategoryIndex,
        AchievementCriteria,
        AchievementMedia,
        AchievementMediaReference,
        AchievementNextAchievement,
        AchievementSummary,
        AchievementSummaryCategory,
        AchievementsIndex,
    ]
);

legacy_types!(
    auction_house,
    "Use world_of_warcraft::auction_house::types instead. This path will be removed in v1.0.0.",
    [
        Auction, AuctionItem, AuctionItemModifier, Auctions,
    ], enum AuctionTimeLeft
);

legacy_types!(
    azerite_essence,
    "Use world_of_warcraft::azerite_essence::types instead. This path will be removed in v1.0.0.",
    [
        AzeriteEssence,
        AzeriteEssenceDetail,
        AzeriteEssenceIndex,
        AzeriteEssenceMedia,
        AzeriteEssencePower,
        AzeriteEssencePowerSpell,
        AzeriteEssenceSearchData,
        AzeriteEssenceSearchParameters,
        AzeriteEssenceSearchResponseItem,
        AzeriteEssenceSpecialization,
    ]
);

legacy_types!(
    character_achievements,
    "Use world_of_warcraft::character_achievements::types instead. This path will be removed in v1.0.0.",
    [
        CharacterAchievement,
        CharacterAchievementCategory,
        CharacterAchievementCategoryProgress,
        CharacterAchievementCharacter,
        CharacterAchievementCriteria,
        CharacterAchievementInfo,
        CharacterAchievementRealm,
        CharacterAchievementRecentEvent,
        CharacterAchievementStatistic,
        CharacterAchievementStatisticsCategory,
        CharacterAchievementStatisticsResponse,
        CharacterAchievementStatisticsSubCategory,
        CharacterAchievementsSummaryResponse,
    ]
);

legacy_types!(
    character_appearance,
    "Use world_of_warcraft::character_appearance::types instead. This path will be removed in v1.0.0.",
    [
        CharacterAppearanceCharacter,
        CharacterAppearanceClass,
        CharacterAppearanceColor,
        CharacterAppearanceCustomization,
        CharacterAppearanceCustomizationChoice,
        CharacterAppearanceCustomizationOption,
        CharacterAppearanceFaction,
        CharacterAppearanceGender,
        CharacterAppearanceGuildCrest,
        CharacterAppearanceGuildCrestBackground,
        CharacterAppearanceGuildCrestBorder,
        CharacterAppearanceGuildCrestEmblem,
        CharacterAppearanceInventoryType,
        CharacterAppearanceItem,
        CharacterAppearanceItemAppearance,
        CharacterAppearanceItemArmor,
        CharacterAppearanceItemArmorDisplay,
        CharacterAppearanceItemBinding,
        CharacterAppearanceItemClass,
        CharacterAppearanceItemClassInfo,
        CharacterAppearanceItemClassRequirement,
        CharacterAppearanceItemDurability,
        CharacterAppearanceItemEnchantment,
        CharacterAppearanceItemEnchantmentSlot,
        CharacterAppearanceItemInfo,
        CharacterAppearanceItemLevel,
        CharacterAppearanceItemLevelRequirement,
        CharacterAppearanceItemRaceInfo,
        CharacterAppearanceItemRaceRequirement,
        CharacterAppearanceItemRequirements,
        CharacterAppearanceItemSellPrice,
        CharacterAppearanceItemSellPriceDisplay,
        CharacterAppearanceItemSet,
        CharacterAppearanceItemSetEffect,
        CharacterAppearanceItemSetInfo,
        CharacterAppearanceItemSetItem,
        CharacterAppearanceItemSlot,
        CharacterAppearanceItemSocket,
        CharacterAppearanceItemSocketType,
        CharacterAppearanceItemSpell,
        CharacterAppearanceItemSpellInfo,
        CharacterAppearanceItemStat,
        CharacterAppearanceItemStatDisplay,
        CharacterAppearanceItemStatType,
        CharacterAppearanceItemSubclass,
        CharacterAppearanceItemTransmog,
        CharacterAppearanceItemTransmogInfo,
        CharacterAppearanceItemWeapon,
        CharacterAppearanceItemWeaponAttackSpeed,
        CharacterAppearanceItemWeaponDamage,
        CharacterAppearanceItemWeaponDamageClass,
        CharacterAppearanceItemWeaponDps,
        CharacterAppearanceRace,
        CharacterAppearanceRealm,
        CharacterAppearanceRgba,
        CharacterAppearanceSpecialization,
        CharacterAppearanceSummaryResponse,
    ]
);

legacy_types!(
    character_collections,
    "Use world_of_warcraft::character_collections::types instead. This path will be removed in v1.0.0.",
    [
        CharacterCollectionsCharacter,
        CharacterCollectionsIndexResponse,
        CharacterCollectionsLinks,
        CharacterCollectionsRealm,
        CharacterHeirloom,
        CharacterHeirloomItem,
        CharacterHeirloomItemBonus,
        CharacterHeirloomUpgradeBonus,
        CharacterHeirloomsCollectionSummaryResponse,
        CharacterMount,
        CharacterMountInfo,
        CharacterMountsCollectionSummaryResponse,
        CharacterPet,
        CharacterPetCreatureDisplay,
        CharacterPetQuality,
        CharacterPetSpecies,
        CharacterPetStats,
        CharacterPetsCollectionSummaryResponse,
        CharacterToy,
        CharacterToyItem,
        CharacterToysCollectionSummaryResponse,
        CharacterTransmogAppearance,
        CharacterTransmogCollectionSummaryResponse,
        CharacterTransmogItem,
    ]
);

legacy_types!(
    character_encounters,
    "Use world_of_warcraft::character_encounters::types instead. This path will be removed in v1.0.0.",
    [
        CharacterDungeonDifficulty,
        CharacterDungeonEncounter,
        CharacterDungeonEncounterInfo,
        CharacterDungeonExpansion,
        CharacterDungeonExpansionInfo,
        CharacterDungeonInstance,
        CharacterDungeonInstanceInfo,
        CharacterDungeonMode,
        CharacterDungeonProgress,
        CharacterDungeonStatus,
        CharacterDungeonsResponse,
        CharacterEncountersCharacter,
        CharacterEncountersRealm,
        CharacterEncountersSummaryResponse,
        CharacterRaidDifficulty,
        CharacterRaidEncounter,
        CharacterRaidEncounterInfo,
        CharacterRaidExpansion,
        CharacterRaidExpansionInfo,
        CharacterRaidInstance,
        CharacterRaidInstanceInfo,
        CharacterRaidMode,
        CharacterRaidProgress,
        CharacterRaidStatus,
        CharacterRaidsResponse,
    ]
);

legacy_types!(
    character_equipment,
    "Use world_of_warcraft::character_equipment::types instead. This path will be removed in v1.0.0.",
    [
        CharacterEquipmentCharacter,
        CharacterEquipmentRealm,
        CharacterEquipmentSummaryResponse,
        CharacterEquippedItem,
        CharacterInventoryType,
        CharacterItem,
        CharacterItemArmor,
        CharacterItemArmorDisplay,
        CharacterItemAzeriteDetails,
        CharacterItemAzeriteEssence,
        CharacterItemAzeriteEssenceInfo,
        CharacterItemAzeritePower,
        CharacterItemBinding,
        CharacterItemClass,
        CharacterItemClassInfo,
        CharacterItemClassRequirement,
        CharacterItemColor,
        CharacterItemDurability,
        CharacterItemEnchantment,
        CharacterItemEnchantmentSlot,
        CharacterItemLevel,
        CharacterItemLevelRequirement,
        CharacterItemQuality,
        CharacterItemRaceInfo,
        CharacterItemRaceRequirement,
        CharacterItemRequirements,
        CharacterItemSellPrice,
        CharacterItemSellPriceDisplay,
        CharacterItemSet,
        CharacterItemSetEffect,
        CharacterItemSetInfo,
        CharacterItemSetItem,
        CharacterItemSlot,
        CharacterItemSocket,
        CharacterItemSocketType,
        CharacterItemSpell,
        CharacterItemSpellInfo,
        CharacterItemSpellTooltip,
        CharacterItemStat,
        CharacterItemStatDisplay,
        CharacterItemStatType,
        CharacterItemSubclass,
        CharacterItemTransmog,
        CharacterItemTransmogInfo,
        CharacterItemWeapon,
        CharacterItemWeaponAttackSpeed,
        CharacterItemWeaponDamage,
        CharacterItemWeaponDamageClass,
        CharacterItemWeaponDps,
    ]
);

legacy_types!(
    character_hunter_pets,
    "Use world_of_warcraft::character_hunter_pets::types instead. This path will be removed in v1.0.0.",
    [
        CharacterHunterPet,
        CharacterHunterPetCreature,
        CharacterHunterPetQuality,
        CharacterHunterPetSpecification,
        CharacterHunterPetSpecificationInfo,
        CharacterHunterPetStats,
        CharacterHunterPetsCharacter,
        CharacterHunterPetsRealm,
        CharacterHunterPetsSummaryResponse,
    ]
);

legacy_types!(
    character_media,
    "Use world_of_warcraft::character_media::types instead. This path will be removed in v1.0.0.",
    [
        CharacterMediaAsset,
        CharacterMediaCharacter,
        CharacterMediaRealm,
        CharacterMediaSummaryResponse,
    ]
);

legacy_types!(
    character_mythic_keystone_profile,
    "Use world_of_warcraft::character_mythic_keystone_profile::types instead. This path will be removed in v1.0.0.",
    [
        CharacterMythicKeystoneProfileAffix,
        CharacterMythicKeystoneProfileCharacter,
        CharacterMythicKeystoneProfileCurrentPeriod,
        CharacterMythicKeystoneProfileDungeon,
        CharacterMythicKeystoneProfileIndexResponse,
        CharacterMythicKeystoneProfileMember,
        CharacterMythicKeystoneProfileMemberCharacter,
        CharacterMythicKeystoneProfileMemberRace,
        CharacterMythicKeystoneProfileMemberRealm,
        CharacterMythicKeystoneProfileMemberSpecialization,
        CharacterMythicKeystoneProfilePeriod,
        CharacterMythicKeystoneProfileRating,
        CharacterMythicKeystoneProfileRatingColor,
        CharacterMythicKeystoneProfileRealm,
        CharacterMythicKeystoneProfileRun,
        CharacterMythicKeystoneProfileSeason,
        CharacterMythicKeystoneSeasonDetailsResponse,
    ]
);

legacy_types!(
    character_professions,
    "Use world_of_warcraft::character_professions::types instead. This path will be removed in v1.0.0.",
    [
        CharacterProfession,
        CharacterProfessionInfo,
        CharacterProfessionRecipe,
        CharacterProfessionTier,
        CharacterProfessionTierInfo,
        CharacterProfessionsCharacter,
        CharacterProfessionsRealm,
        CharacterProfessionsSummaryResponse,
    ]
);

legacy_types!(
    character_profile,
    "Use world_of_warcraft::character_profile::types instead. This path will be removed in v1.0.0.",
    [
        CharacterClass,
        CharacterCovenant,
        CharacterCovenantInfo,
        CharacterFaction,
        CharacterGender,
        CharacterGuild,
        CharacterProfileResponse,
        CharacterProfileStatusResponse,
        CharacterRace,
        CharacterRealm,
        CharacterSpecialization,
        CharacterTitle,
    ]
);

legacy_types!(
    character_pvp,
    "Use world_of_warcraft::character_pvp::types instead. This path will be removed in v1.0.0.",
    [
        CharacterPvpBracket,
        CharacterPvpBracketStatisticsResponse,
        CharacterPvpCharacter,
        CharacterPvpRealm,
        CharacterPvpSeason,
        CharacterPvpSeasonMatchStatistics,
        CharacterPvpSummaryResponse,
        CharacterPvpTier,
        CharacterPvpWeeklyMatchStatistics,
    ]
);

legacy_types!(
    character_quests,
    "Use world_of_warcraft::character_quests::types instead. This path will be removed in v1.0.0.",
    [
        CharacterCompletedQuest,
        CharacterCompletedQuestsResponse,
        CharacterQuest,
        CharacterQuestsCharacter,
        CharacterQuestsRealm,
        CharacterQuestsResponse,
    ]
);

legacy_types!(
    character_reputations,
    "Use world_of_warcraft::character_reputations::types instead. This path will be removed in v1.0.0.",
    [
        CharacterReputation,
        CharacterReputationFaction,
        CharacterReputationParagon,
        CharacterReputationStanding,
        CharacterReputationsCharacter,
        CharacterReputationsRealm,
        CharacterReputationsSummaryResponse,
    ]
);

legacy_types!(
    character_soulbinds,
    "Use world_of_warcraft::character_soulbinds::types instead. This path will be removed in v1.0.0.",
    [
        CharacterSoulbind,
        CharacterSoulbindConduitSocket,
        CharacterSoulbindConduitSocketInfo,
        CharacterSoulbindInfo,
        CharacterSoulbindTrait,
        CharacterSoulbindTraitInfo,
        CharacterSoulbindsCharacter,
        CharacterSoulbindsRealm,
        CharacterSoulbindsResponse,
    ]
);

legacy_types!(
    character_specializations,
    "Use world_of_warcraft::character_specializations::types instead. This path will be removed in v1.0.0.",
    [
        CharacterActiveSpecialization,
        CharacterPvpTalent,
        CharacterPvpTalentInfo,
        CharacterPvpTalentSlot,
        CharacterPvpTalentSpellInfo,
        CharacterPvpTalentSpellTooltip,
        CharacterSpecialization,
        CharacterSpecializationInfo,
        CharacterSpecializationsCharacter,
        CharacterSpecializationsRealm,
        CharacterSpecializationsSummaryResponse,
        CharacterTalent,
        CharacterTalentInfo,
        CharacterTalentSpellInfo,
        CharacterTalentSpellTooltip,
    ]
);

legacy_types!(
    character_statistics,
    "Use world_of_warcraft::character_statistics::types instead. This path will be removed in v1.0.0.",
    [
        CharacterStatisticsCategory,
        CharacterStatisticsCharacter,
        CharacterStatisticsRealm,
        CharacterStatisticsStatistic,
        CharacterStatisticsSubCategory,
        CharacterStatisticsSummaryResponse,
    ]
);

legacy_types!(
    character_titles,
    "Use world_of_warcraft::character_titles::types instead. This path will be removed in v1.0.0.",
    [
        CharacterTitle,
        CharacterTitlesCharacter,
        CharacterTitlesRealm,
        CharacterTitlesSummaryResponse,
    ]
);

legacy_types!(
    connected_realm,
    "Use world_of_warcraft::connected_realm::types instead. This path will be removed in v1.0.0.",
    [ConnectedRealm, ConnectedRealmsIndex,]
);

legacy_types!(
    covenant,
    "Use world_of_warcraft::covenant::types instead. This path will be removed in v1.0.0.",
    [
        ConduitIndexResponse,
        ConduitItem,
        ConduitRank,
        ConduitResponse,
        ConduitSocketType,
        ConduitSpell,
        ConduitSpellTooltip,
        ConduitSummary,
        CovenantClassAbility,
        CovenantIndexResponse,
        CovenantMediaAsset,
        CovenantMediaResponse,
        CovenantRenownReward,
        CovenantResponse,
        CovenantReward,
        CovenantSignatureAbility,
        CovenantSoulbind,
        CovenantSummary,
        SoulbindCoordinates,
        SoulbindCovenant,
        SoulbindCreature,
        SoulbindFollower,
        SoulbindIndexResponse,
        SoulbindResponse,
        SoulbindSpell,
        SoulbindSpellTooltip,
        SoulbindSummary,
        SoulbindTalent,
        SoulbindTalentInfo,
        SoulbindTalentNode,
        SoulbindTalentTooltip,
        SoulbindTree,
        SoulbindTreeTalent,
    ]
);

legacy_types!(
    creature,
    "Use world_of_warcraft::creature::types instead. This path will be removed in v1.0.0.",
    [
        Creature,
        CreatureDisplay,
        CreatureFamily,
        CreatureFamilyIndex,
        CreatureFamilyMedia,
        CreatureFamilyMediaAsset,
        CreatureFamilyMediaSummary,
        CreatureFamilySpecialization,
        CreatureFamilySummary,
        CreatureSearchData,
        CreatureSearchDisplay,
        CreatureSearchFamily,
        CreatureSearchParameters,
        CreatureSearchResponseItem,
        CreatureSearchType,
        CreatureType,
        CreatureTypeSummary,
        CreatureTypesIndex,
    ]
);

legacy_types!(
    guild,
    "Use world_of_warcraft::guild::types instead. This path will be removed in v1.0.0.",
    [
        GuildAchievement,
        GuildAchievementCriteria,
        GuildAchievementGuild,
        GuildAchievementInfo,
        GuildAchievements,
        GuildAchievementsResponse,
        GuildActivity,
        GuildActivityCharacter,
        GuildActivityInfo,
        GuildActivityItem,
        GuildActivityResponse,
        GuildCategory,
        GuildCategoryProgress,
        GuildCharacter,
        GuildCharacterRealm,
        GuildFaction,
        GuildMember,
        GuildPlayableClass,
        GuildPlayableRace,
        GuildRealm,
        GuildRecentActivity,
        GuildResponse,
        GuildRosterMember,
        GuildRosterResponse,
    ]
);

legacy_types!(
    guild_crest,
    "Use world_of_warcraft::guild_crest::types instead. This path will be removed in v1.0.0.",
    [
        GuildCrestAsset,
        GuildCrestBackground,
        GuildCrestBorderAsset,
        GuildCrestBorderEmblemResponse,
        GuildCrestBorderMedia,
        GuildCrestColors,
        GuildCrestComponent,
        GuildCrestComponentsIndexResponse,
        GuildCrestEmblem,
        GuildCrestEmblemAsset,
        GuildCrestEmblemMedia,
        GuildCrestEmblemMediaSummary,
        GuildCrestIndex,
        GuildCrestMedia,
        GuildCrestRGBA,
    ]
);

legacy_types!(
    heirloom,
    "Use world_of_warcraft::heirloom::types instead. This path will be removed in v1.0.0.",
    [
        Heirloom,
        HeirloomIndex,
        HeirloomItem,
        HeirloomMedia,
        HeirloomSource,
        HeirloomStat,
        HeirloomStatDisplay,
        HeirloomSummary,
        HeirloomUpgrade,
        HeirloomUpgradeItem,
        HeirloomUpgradeItemClass,
        HeirloomUpgradeLevel,
        HeirloomUpgradeMedia,
        HeirloomUpgradeRequirements,
        HeirloomUpgradeRequirementsLevel,
        HeirloomUpgradeUpgrade,
        HeirloomWeapon,
        HeirloomWeaponAttackSpeed,
        HeirloomWeaponDPS,
        HeirloomWeaponDamage,
    ]
);

legacy_types!(
    item,
    "Use world_of_warcraft::item::types instead. This path will be removed in v1.0.0.",
    [
        Item,
        ItemAppearance,
        ItemClass,
        ItemClassResponse,
        ItemDurability,
        ItemIndex,
        ItemLevel,
        ItemMedia,
        ItemMediaAsset,
        ItemMediaResponse,
        ItemReference,
        ItemRequirement,
        ItemRequirements,
        ItemSearchClass,
        ItemSearchData,
        ItemSearchMedia,
        ItemSearchParameters,
        ItemSearchResponseItem,
        ItemSearchSubclass,
        ItemSetEffect,
        ItemSetItem,
        ItemSetResponse,
        ItemSpell,
        ItemStat,
        ItemStatDisplay,
        ItemSubclass,
        ItemSubclassResponse,
        ItemSubclassSummary,
        ItemSummary,
        PreviewItem,
        SpellReference,
        Weapon,
        WeaponAttackSpeed,
        WeaponDamage,
        WeaponDps,
    ]
);

legacy_types!(
    journal,
    "Use world_of_warcraft::journal::types instead. This path will be removed in v1.0.0.",
    [
        JournalEncounterCategory,
        JournalEncounterCreature,
        JournalEncounterCreatureDisplay,
        JournalEncounterIndexResponse,
        JournalEncounterInstance,
        JournalEncounterItem,
        JournalEncounterItemInfo,
        JournalEncounterResponse,
        JournalEncounterSearchData,
        JournalEncounterSearchParameters,
        JournalEncounterSearchResponseItem,
        JournalEncounterSection,
        JournalEncounterSummary,
        JournalExpansionDungeon,
        JournalExpansionIndexResponse,
        JournalExpansionResponse,
        JournalExpansionSummary,
        JournalInstanceArea,
        JournalInstanceCategory,
        JournalInstanceEncounter,
        JournalInstanceExpansion,
        JournalInstanceIndexResponse,
        JournalInstanceMap,
        JournalInstanceMedia,
        JournalInstanceMediaAsset,
        JournalInstanceMediaResponse,
        JournalInstanceMode,
        JournalInstanceModeInfo,
        JournalInstanceResponse,
        JournalInstanceSummary,
    ]
);

legacy_types!(
    media_search,
    "Use world_of_warcraft::media_search::types instead. This path will be removed in v1.0.0.",
    [
        Key,
        MediaAsset,
        MediaSearchData,
        MediaSearchParameters,
        MediaSearchResponse,
        MediaSearchResponseItem,
    ]
);

legacy_types!(
    modified_crafting,
    "Use world_of_warcraft::modified_crafting::types instead. This path will be removed in v1.0.0.",
    [
        CompatibleCategory,
        ModifiedCraftingCategory,
        ModifiedCraftingCategoryIndex,
        ModifiedCraftingCategorySummary,
        ModifiedCraftingIndex,
        ModifiedCraftingReagentSlotType,
        ModifiedCraftingReagentSlotTypeIndex,
        ModifiedCraftingSlotTypeSummary,
    ]
);

legacy_types!(
    mount,
    "Use world_of_warcraft::mount::types instead. This path will be removed in v1.0.0.",
    [
        Mount,
        MountCreatureDisplay,
        MountIndex,
        MountRequirements,
        MountSearchCreatureDisplay,
        MountSearchData,
        MountSearchFaction,
        MountSearchParameters,
        MountSearchResponseItem,
        MountSearchSource,
        MountSummary,
    ]
);

legacy_types!(
    mythic_keystone_affix,
    "Use world_of_warcraft::mythic_keystone_affix::types instead. This path will be removed in v1.0.0.",
    [
        MythicKeystoneAffix,
        MythicKeystoneAffixIndex,
        MythicKeystoneAffixMedia,
        MythicKeystoneAffixMediaAsset,
        MythicKeystoneAffixMediaResponse,
        MythicKeystoneAffixSummary,
    ]
);

legacy_types!(
    mythic_keystone_dungeon,
    "Use world_of_warcraft::mythic_keystone_dungeon::types instead. This path will be removed in v1.0.0.",
    [
        MythicKeystoneDungeon,
        MythicKeystoneDungeonIndex,
        MythicKeystoneDungeonMap,
        MythicKeystoneDungeonMedia,
        MythicKeystoneDungeonReference,
        MythicKeystoneDungeonSummary,
        MythicKeystoneDungeonZone,
        MythicKeystoneIndex,
        MythicKeystonePeriod,
        MythicKeystonePeriodIndex,
        MythicKeystonePeriodSummary,
        MythicKeystoneSeason,
        MythicKeystoneSeasonIndex,
        MythicKeystoneSeasonSummary,
        MythicKeystoneUpgrade,
    ]
);

legacy_types!(
    mythic_keystone_leaderboard,
    "Use world_of_warcraft::mythic_keystone_leaderboard::types instead. This path will be removed in v1.0.0.",
    [
        MythicKeystoneAffixReference,
        MythicKeystoneGroup,
        MythicKeystoneGroupMember,
        MythicKeystoneLeaderboard,
        MythicKeystoneLeaderboardIndex,
        MythicKeystoneLeaderboardMap,
        MythicKeystoneLeaderboardRealm,
        MythicKeystoneLeaderboardSummary,
        MythicKeystoneProfile,
        MythicKeystoneRealm,
        MythicKeystoneSpecialization,
    ]
);

legacy_types!(
    mythic_raid_leaderboard,
    "Use world_of_warcraft::mythic_raid_leaderboard::types instead. This path will be removed in v1.0.0.",
    [
        MythicRaidGroup,
        MythicRaidGroupMember,
        MythicRaidLeaderboard,
        MythicRaidLeaderboardIndex,
        MythicRaidLeaderboardMap,
        MythicRaidLeaderboardRealm,
        MythicRaidLeaderboardSummary,
        MythicRaidProfile,
        MythicRaidRealm,
        MythicRaidSpecialization,
    ]
);

legacy_types!(
    pet,
    "Use world_of_warcraft::pet::types instead. This path will be removed in v1.0.0.",
    [
        PetAbility,
        PetAbilityIndexResponse,
        PetAbilityInfo,
        PetAbilityMediaResponse,
        PetAbilityResponse,
        PetAbilitySummary,
        PetBattlePetType,
        PetCreature,
        PetIndexResponse,
        PetMediaAsset,
        PetMediaResponse,
        PetResponse,
        PetSource,
        PetSummary,
    ]
);

legacy_types!(
    playable_class,
    "Use world_of_warcraft::playable_class::types instead. This path will be removed in v1.0.0.",
    [
        PlayableClassGenderName,
        PlayableClassIndexResponse,
        PlayableClassMediaAsset,
        PlayableClassMediaResponse,
        PlayableClassPowerType,
        PlayableClassRace,
        PlayableClassResponse,
        PlayableClassSpecialization,
        PlayableClassSummary,
        PvpTalentSlot,
        PvpTalentSlotsResponse,
    ]
);

legacy_types!(
    playable_race,
    "Use world_of_warcraft::playable_race::types instead. This path will be removed in v1.0.0.",
    [
        PlayableRaceClass,
        PlayableRaceFaction,
        PlayableRaceGenderName,
        PlayableRaceIndexResponse,
        PlayableRaceInfo,
        PlayableRaceResponse,
        PlayableRaceSummary,
    ]
);

legacy_types!(
    playable_specialization,
    "Use world_of_warcraft::playable_specialization::types instead. This path will be removed in v1.0.0.",
    [
        PlayableSpecializationClass,
        PlayableSpecializationGenderDescription,
        PlayableSpecializationIndexResponse,
        PlayableSpecializationMediaAsset,
        PlayableSpecializationMediaResponse,
        PlayableSpecializationResponse,
        PlayableSpecializationSummary,
    ]
);

legacy_types!(
    power_type,
    "Use world_of_warcraft::power_type::types instead. This path will be removed in v1.0.0.",
    [
        Key,
        PowerTypeIndexResponse,
        PowerTypeResponse,
        PowerTypeSummary,
    ]
);

legacy_types!(
    profession,
    "Use world_of_warcraft::profession::types instead. This path will be removed in v1.0.0.",
    [
        ProfessionIndexResponse,
        ProfessionMediaAsset,
        ProfessionMediaResponse,
        ProfessionRecipe,
        ProfessionResponse,
        ProfessionSkillTier,
        ProfessionSkillTierCategory,
        ProfessionSkillTierResponse,
        ProfessionSummary,
        RecipeCraftedItem,
        RecipeMediaAsset,
        RecipeMediaResponse,
        RecipeReagent,
        RecipeReagentItem,
        RecipeResponse,
    ]
);

legacy_types!(
    pvp_season,
    "Use world_of_warcraft::pvp_season::types instead. This path will be removed in v1.0.0.",
    [
        AchievementSummary,
        Bracket,
        Character,
        Entry,
        Faction,
        FactionType,
        Key,
        LeaderboardLink,
        LeaderboardSummary,
        PvpLeaderboardIndexResponse,
        PvpLeaderboardResponse,
        PvpRewardsIndexResponse,
        PvpSeasonIndexResponse,
        PvpSeasonResponse,
        Realm,
        Reward,
        RewardLink,
        Season,
        SeasonMatchStatistics,
        SpecializationSummary,
    ]
);

legacy_types!(
    pvp_tier,
    "Use world_of_warcraft::pvp_tier::types instead. This path will be removed in v1.0.0.",
    [
        Bracket,
        Key,
        Media,
        MediaAsset,
        PvpTierIndexResponse,
        PvpTierMediaResponse,
        PvpTierResponse,
        TierSummary,
    ]
);

legacy_types!(
    quest,
    "Use world_of_warcraft::quest::types instead. This path will be removed in v1.0.0.",
    [
        QuestArea,
        QuestAreaIndexResponse,
        QuestAreaResponse,
        QuestAreaSummary,
        QuestCategoryIndexResponse,
        QuestCategoryResponse,
        QuestCategorySummary,
        QuestFaction,
        QuestIndexResponse,
        QuestItem,
        QuestRequirements,
        QuestResponse,
        QuestRewardItem,
        QuestRewards,
        QuestSummary,
        QuestTypeIndexResponse,
        QuestTypeResponse,
        QuestTypeSummary,
    ]
);

legacy_types!(
    realm,
    "Use world_of_warcraft::realm::types instead. This path will be removed in v1.0.0.",
    [
        Realm,
        RealmIndex,
        RealmRegion,
        RealmSearchParameters,
        RealmSearchResponse,
        RealmSummary,
    ]
);

legacy_types!(
    region,
    "Use world_of_warcraft::region::types instead. This path will be removed in v1.0.0.",
    [Region, RegionIndex,]
);

legacy_types!(
    reputations,
    "Use world_of_warcraft::reputations::types instead. This path will be removed in v1.0.0.",
    [
        FactionSummary,
        Key,
        ReputationFaction,
        ReputationFactionIndex,
        ReputationFactionIndexResponse,
        ReputationFactionResponse,
        ReputationFactionSummary,
        ReputationTier,
        ReputationTiers,
        ReputationTiersIndex,
        ReputationTiersIndexResponse,
        ReputationTiersItem,
        ReputationTiersResponse,
        ReputationTiersSummary,
        Tier,
    ]
);

legacy_types!(
    spell,
    "Use world_of_warcraft::spell::types instead. This path will be removed in v1.0.0.",
    [
        SpellMediaAsset,
        SpellMediaResponse,
        SpellResponse,
        SpellSearchData,
        SpellSearchMedia,
        SpellSearchParameters,
        SpellSearchResponse,
        SpellSearchResponseItem,
        #[allow(deprecated)]
        SpellSearchResult,
    ]
);

legacy_types!(
    talent,
    "Use world_of_warcraft::talent::types instead. This path will be removed in v1.0.0.",
    [
        ClassSummary,
        ClassTalentNode,
        ClassTalentNodeRank,
        Key,
        MediaLink,
        NodeType,
        PvpTalentIndexResponse,
        PvpTalentResponse,
        Rank,
        RankDescription,
        RestrictionLine,
        SpecTalentNode,
        SpecTalentNodeRank,
        SpecTalentTree,
        SpecializationSummary,
        SpellSummary,
        SpellTooltip,
        TalentIndexResponse,
        TalentNode,
        TalentResponse,
        TalentSummary,
        TalentTree,
        TalentTreeIndexResponse,
        TalentTreeNodesResponse,
        TalentTreeResponse,
        Tooltip,
    ]
);

legacy_types!(
    tech_talent,
    "Use world_of_warcraft::tech_talent::types instead. This path will be removed in v1.0.0.",
    [
        ClassSummary,
        Key,
        Media,
        MediaAsset,
        TalentSummary,
        TalentTree,
        TechTalentIndexResponse,
        TechTalentMediaResponse,
        TechTalentResponse,
        TechTalentTreeIndexResponse,
        TechTalentTreeResponse,
    ]
);

legacy_types!(
    title,
    "Use world_of_warcraft::title::types instead. This path will be removed in v1.0.0.",
    [Title, TitleGenderName, TitleIndex, TitleSummary,]
);

legacy_types!(
    toy,
    "Use world_of_warcraft::toy::types instead. This path will be removed in v1.0.0.",
    [Toy, ToyIndex, ToyItem, ToyMedia, ToySummary,]
);

legacy_types!(
    wow_token,
    "Use world_of_warcraft::wow_token::types instead. This path will be removed in v1.0.0.",
    [WowTokenIndex,]
);
