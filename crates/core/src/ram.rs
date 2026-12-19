//! Adresy zmiennych WRAM i HRAM używanych przez procedury walki (ETAP R9a), z `pokered.sym` (pokered `3c81434`, `make red`).
//!
//! Procedury walki czytają i zapisują pamięć po adresie ([`crate::mem::Gb::r8`], [`crate::mem::Gb::w8`]) — wiele z tych
//! zmiennych leży w uniach WRAM na bajtach innych zmiennych modelu (D63). Zgodność adresów z lokalnym `pokered.sym`
//! sprawdza test w `rustred-asm`.

/// `wChannelSoundIDs` ($C026).
pub const W_CHANNEL_SOUND_IDS: u16 = 0xC026;
/// `wChannelCommandPointers` ($C006, 8 słów).
pub const W_CHANNEL_COMMAND_POINTERS: u16 = 0xC006;
/// `wChannelReturnAddresses` ($C016, 8 słów).
pub const W_CHANNEL_RETURN_ADDRESSES: u16 = 0xC016;
/// `wChannelFlags1` ($C02E).
pub const W_CHANNEL_FLAGS1: u16 = 0xC02E;
/// `wChannelFlags2` ($C036).
pub const W_CHANNEL_FLAGS2: u16 = 0xC036;
/// `wChannelNoteDelayCounters` ($C0B6).
pub const W_CHANNEL_NOTE_DELAY_COUNTERS: u16 = 0xC0B6;
/// `wChannelLoopCounters` ($C0BE).
pub const W_CHANNEL_LOOP_COUNTERS: u16 = 0xC0BE;
/// `wChannelNoteSpeeds` ($C0C6).
pub const W_CHANNEL_NOTE_SPEEDS: u16 = 0xC0C6;
/// `wChannelNoteDelayCountersFractionalPart` ($C0CE).
pub const W_CHANNEL_NOTE_DELAY_COUNTERS_FRACTIONAL_PART: u16 = 0xC0CE;
/// `wSfxTempo` ($C0EA, big endian).
pub const W_SFX_TEMPO: u16 = 0xC0EA;
/// `wFlashScreenLongCounter` ($D08A; ETAP R17).
pub const W_FLASH_SCREEN_LONG_COUNTER: u16 = 0xD08A;
/// `wNumShootingBalls` ($D08A; ETAP R17).
pub const W_NUM_SHOOTING_BALLS: u16 = 0xD08A;
/// `wSpiralBallsBaseY` ($D08A; ETAP R17).
pub const W_SPIRAL_BALLS_BASE_Y: u16 = 0xD08A;
/// `wSpiralBallsBaseX` ($D08B; ETAP R17).
pub const W_SPIRAL_BALLS_BASE_X: u16 = 0xD08B;
/// `wFallingObjectMovementByte` ($D08A; ETAP R17).
pub const W_FALLING_OBJECT_MOVEMENT_BYTE: u16 = 0xD08A;
/// `wNumFallingObjects` ($D08B; ETAP R17).
pub const W_NUM_FALLING_OBJECTS: u16 = 0xD08B;
/// `wUnusedWaterDropletsByte` ($D08A; ETAP R17).
pub const W_UNUSED_WATER_DROPLETS_BYTE: u16 = 0xD08A;
/// `wSlideMonUpBottomRowLeftTile` ($D09F; ETAP R17).
pub const W_SLIDE_MON_UP_BOTTOM_ROW_LEFT_TILE: u16 = 0xD09F;
/// `wSquishMonCurrentDirection` ($D09F; ETAP R17).
pub const W_SQUISH_MON_CURRENT_DIRECTION: u16 = 0xD09F;
/// `wDropletTile` ($D09F; ETAP R17).
pub const W_DROPLET_TILE: u16 = 0xD09F;
/// `wFallingObjectsMovementData` ($CD3D; ETAP R17).
pub const W_FALLING_OBJECTS_MOVEMENT_DATA: u16 = 0xCD3D;
/// `wTempSCX` ($CD3D; ETAP R17).
pub const W_TEMP_SCX: u16 = 0xCD3D;
/// `wSavedY` ($CD3D; ETAP R17).
pub const W_SAVED_Y: u16 = 0xCD3D;
/// `wFrequencyModifier` ($C0F1).
pub const W_FREQUENCY_MODIFIER: u16 = 0xC0F1;
/// `wTempoModifier` ($C0F2).
pub const W_TEMPO_MODIFIER: u16 = 0xC0F2;
/// `wTopMenuItemY` ($CC24).
pub const W_TOP_MENU_ITEM_Y: u16 = 0xCC24;
/// `wTopMenuItemX` ($CC25).
pub const W_TOP_MENU_ITEM_X: u16 = 0xCC25;
/// `wCurrentMenuItem` ($CC26).
pub const W_CURRENT_MENU_ITEM: u16 = 0xCC26;
/// `wMaxMenuItem` ($CC28).
pub const W_MAX_MENU_ITEM: u16 = 0xCC28;
/// `wMenuWatchedKeys` ($CC29).
pub const W_MENU_WATCHED_KEYS: u16 = 0xCC29;
/// `wLastMenuItem` ($CC2A).
pub const W_LAST_MENU_ITEM: u16 = 0xCC2A;
/// `wPartyAndBillsPCSavedMenuItem` ($CC2B).
pub const W_PARTY_AND_BILLS_PC_SAVED_MENU_ITEM: u16 = 0xCC2B;
/// `wBattleAndStartSavedMenuItem` ($CC2D).
pub const W_BATTLE_AND_START_SAVED_MENU_ITEM: u16 = 0xCC2D;
/// `wPlayerMoveListIndex` ($CC2E).
pub const W_PLAYER_MOVE_LIST_INDEX: u16 = 0xCC2E;
/// `wPlayerMonNumber` ($CC2F).
pub const W_PLAYER_MON_NUMBER: u16 = 0xCC2F;
/// `wMenuItemToSwap` ($CC35).
pub const W_MENU_ITEM_TO_SWAP: u16 = 0xCC35;
/// `wListScrollOffset` ($CC36).
pub const W_LIST_SCROLL_OFFSET: u16 = 0xCC36;
/// `wSerialExchangeNybbleReceiveData` ($CC3E).
pub const W_SERIAL_EXCHANGE_NYBBLE_RECEIVE_DATA: u16 = 0xCC3E;
/// `wPredefHL` ($CC4F).
pub const W_PREDEF_HL: u16 = 0xCC4F;
/// `wBoostExpByExpAll` ($CC5B).
pub const W_BOOST_EXP_BY_EXP_ALL: u16 = 0xCC5B;
/// `wMiscBattleData` ($CCD3).
pub const W_MISC_BATTLE_DATA: u16 = 0xCCD3;
/// `wCanEvolveFlags` ($CCD3).
pub const W_CAN_EVOLVE_FLAGS: u16 = 0xCCD3;
/// `wForceEvolution` ($CCD4).
pub const W_FORCE_EVOLUTION: u16 = 0xCCD4;
/// `wTestBattlePlayerSelectedMove` ($CCD9).
pub const W_TEST_BATTLE_PLAYER_SELECTED_MOVE: u16 = 0xCCD9;
/// `wMoveMenuType` ($CCDB).
pub const W_MOVE_MENU_TYPE: u16 = 0xCCDB;
/// `wPlayerSelectedMove` ($CCDC).
pub const W_PLAYER_SELECTED_MOVE: u16 = 0xCCDC;
/// `wEnemySelectedMove` ($CCDD).
pub const W_ENEMY_SELECTED_MOVE: u16 = 0xCCDD;
/// `wAICount` ($CCDF).
pub const W_AI_COUNT: u16 = 0xCCDF;
/// `wLastSwitchInEnemyMonHP` ($CCE3).
pub const W_LAST_SWITCH_IN_ENEMY_MON_HP: u16 = 0xCCE3;
/// `wTotalPayDayMoney` ($CCE5).
pub const W_TOTAL_PAY_DAY_MONEY: u16 = 0xCCE5;
/// `wTransformedEnemyMonOriginalDVs` ($CCEB).
pub const W_TRANSFORMED_ENEMY_MON_ORIGINAL_DVS: u16 = 0xCCEB;
/// `wPlayerDisabledMoveNumber` ($CCEE).
pub const W_PLAYER_DISABLED_MOVE_NUMBER: u16 = 0xCCEE;
/// `wEnemyDisabledMoveNumber` ($CCEF).
pub const W_ENEMY_DISABLED_MOVE_NUMBER: u16 = 0xCCEF;
/// `wInHandlePlayerMonFainted` ($CCF0).
pub const W_IN_HANDLE_PLAYER_MON_FAINTED: u16 = 0xCCF0;
/// `wPlayerUsedMove` ($CCF1).
pub const W_PLAYER_USED_MOVE: u16 = 0xCCF1;
/// `wEnemyUsedMove` ($CCF2).
pub const W_ENEMY_USED_MOVE: u16 = 0xCCF2;
/// `wEnemyMonMinimized` ($CCF3).
pub const W_ENEMY_MON_MINIMIZED: u16 = 0xCCF3;
/// `wMoveDidntMiss` ($CCF4).
pub const W_MOVE_DIDNT_MISS: u16 = 0xCCF4;
/// `wPartyFoughtCurrentEnemyFlags` ($CCF5).
pub const W_PARTY_FOUGHT_CURRENT_ENEMY_FLAGS: u16 = 0xCCF5;
/// `wLowHealthAlarmDisabled` ($CCF6).
pub const W_LOW_HEALTH_ALARM_DISABLED: u16 = 0xCCF6;
/// `wPlayerMonMinimized` ($CCF7).
pub const W_PLAYER_MON_MINIMIZED: u16 = 0xCCF7;
/// `wMiscBattleDataEnd` ($CD0F).
pub const W_MISC_BATTLE_DATA_END: u16 = 0xCD0F;
/// `wPlayerMonUnmodifiedLevel` ($CD0F).
pub const W_PLAYER_MON_UNMODIFIED_LEVEL: u16 = 0xCD0F;
/// `wPlayerMonStatMods` ($CD1A).
pub const W_PLAYER_MON_STAT_MODS: u16 = 0xCD1A;
/// `wPlayerMonAttackMod` ($CD1A).
pub const W_PLAYER_MON_ATTACK_MOD: u16 = 0xCD1A;
/// `wPlayerMonStatModsEnd` ($CD22).
pub const W_PLAYER_MON_STAT_MODS_END: u16 = 0xCD22;
/// `wEnemyMonUnmodifiedLevel` ($CD23).
pub const W_ENEMY_MON_UNMODIFIED_LEVEL: u16 = 0xCD23;
/// `wEnemyMonStatMods` ($CD2E).
pub const W_ENEMY_MON_STAT_MODS: u16 = 0xCD2E;
/// `wEnemyMonStatModsEnd` ($CD36).
pub const W_ENEMY_MON_STAT_MODS_END: u16 = 0xCD36;
/// `wInwardSpiralUpdateScreenCounter` ($CD3D).
pub const W_INWARD_SPIRAL_UPDATE_SCREEN_COUNTER: u16 = 0xCD3D;
/// `wBattleTransitionCopyTilesOffset` ($CD3D).
pub const W_BATTLE_TRANSITION_COPY_TILES_OFFSET: u16 = 0xCD3D;
/// `wBattleTransitionCircleScreenQuadrantY` ($CD3D).
pub const W_BATTLE_TRANSITION_CIRCLE_SCREEN_QUADRANT_Y: u16 = 0xCD3D;
/// `wBattleTransitionCircleScreenQuadrantX` ($CD3E).
pub const W_BATTLE_TRANSITION_CIRCLE_SCREEN_QUADRANT_X: u16 = 0xCD3E;
/// `wHUDPokeballGfxOffsetX` ($CD3E).
pub const W_HUD_POKEBALL_GFX_OFFSET_X: u16 = 0xCD3E;
/// `wHUDGraphicsTiles` ($CD3F).
pub const W_HUD_GRAPHICS_TILES: u16 = 0xCD3F;
/// `wHUDCornerTile` ($CD40).
pub const W_HUD_CORNER_TILE: u16 = 0xCD40;
/// `wHUDTriangleTile` ($CD41).
pub const W_HUD_TRIANGLE_TILE: u16 = 0xCD41;
/// `wBattleTransitionSpiralDirection` ($CD47).
pub const W_BATTLE_TRANSITION_SPIRAL_DIRECTION: u16 = 0xCD47;
/// `wActionResultOrTookBattleTurn` ($CD6A).
pub const W_ACTION_RESULT_OR_TOOK_BATTLE_TURN: u16 = 0xCD6A;
/// `wDownscaledMonSize` ($CD6C).
pub const W_DOWNSCALED_MON_SIZE: u16 = 0xCD6C;
/// `wBuffer` ($CEE9).
pub const W_BUFFER: u16 = 0xCEE9;
/// `wLearningMovesFromDayCare` ($CEE9).
pub const W_LEARNING_MOVES_FROM_DAY_CARE: u16 = 0xCEE9;
/// `wBattleResult` ($CF0B).
pub const W_BATTLE_RESULT: u16 = 0xCF0B;
/// `wPlayerHPBarColor` ($CF1D).
pub const W_PLAYER_HP_BAR_COLOR: u16 = 0xCF1D;
/// `wEnemyHPBarColor` ($CF1E).
pub const W_ENEMY_HP_BAR_COLOR: u16 = 0xCF1E;
/// `wCurPartySpecies` ($CF91).
pub const W_CUR_PARTY_SPECIES: u16 = 0xCF91;
/// `wWhichPokemon` ($CF92).
pub const W_WHICH_POKEMON: u16 = 0xCF92;
/// `wHPBarType` ($CF94).
pub const W_HP_BAR_TYPE: u16 = 0xCF94;
/// `wLoadedMon` ($CF98).
pub const W_LOADED_MON: u16 = 0xCF98;
/// `wLoadedMonSpecies` ($CF98).
pub const W_LOADED_MON_SPECIES: u16 = 0xCF98;
/// `wLoadedMonHP` ($CF99).
pub const W_LOADED_MON_HP: u16 = 0xCF99;
/// `wLoadedMonStatus` ($CF9C).
pub const W_LOADED_MON_STATUS: u16 = 0xCF9C;
/// `wLoadedMonLevel` ($CFB9).
pub const W_LOADED_MON_LEVEL: u16 = 0xCFB9;
/// `wLoadedMonMaxHP` ($CFBA).
pub const W_LOADED_MON_MAX_HP: u16 = 0xCFBA;
/// `wEnemyMoveNum` ($CFCC).
pub const W_ENEMY_MOVE_NUM: u16 = 0xCFCC;
/// `wEnemyMoveEffect` ($CFCD).
pub const W_ENEMY_MOVE_EFFECT: u16 = 0xCFCD;
/// `wEnemyMovePower` ($CFCE).
pub const W_ENEMY_MOVE_POWER: u16 = 0xCFCE;
/// `wEnemyMoveType` ($CFCF).
pub const W_ENEMY_MOVE_TYPE: u16 = 0xCFCF;
/// `wEnemyMoveAccuracy` ($CFD0).
pub const W_ENEMY_MOVE_ACCURACY: u16 = 0xCFD0;
/// `wEnemyMoveMaxPP` ($CFD1).
pub const W_ENEMY_MOVE_MAX_PP: u16 = 0xCFD1;
/// `wPlayerMoveNum` ($CFD2).
pub const W_PLAYER_MOVE_NUM: u16 = 0xCFD2;
/// `wPlayerMoveEffect` ($CFD3).
pub const W_PLAYER_MOVE_EFFECT: u16 = 0xCFD3;
/// `wPlayerMovePower` ($CFD4).
pub const W_PLAYER_MOVE_POWER: u16 = 0xCFD4;
/// `wPlayerMoveType` ($CFD5).
pub const W_PLAYER_MOVE_TYPE: u16 = 0xCFD5;
/// `wPlayerMoveAccuracy` ($CFD6).
pub const W_PLAYER_MOVE_ACCURACY: u16 = 0xCFD6;
/// `wPlayerMoveMaxPP` ($CFD7).
pub const W_PLAYER_MOVE_MAX_PP: u16 = 0xCFD7;
/// `wEnemyMonSpecies2` ($CFD8).
pub const W_ENEMY_MON_SPECIES2: u16 = 0xCFD8;
/// `wBattleMonSpecies2` ($CFD9).
pub const W_BATTLE_MON_SPECIES2: u16 = 0xCFD9;
/// `wEnemyMonNick` ($CFDA).
pub const W_ENEMY_MON_NICK: u16 = 0xCFDA;
/// `wEnemyMon` ($CFE5).
pub const W_ENEMY_MON: u16 = 0xCFE5;
/// `wEnemyMonSpecies` ($CFE5).
pub const W_ENEMY_MON_SPECIES: u16 = 0xCFE5;
/// `wEnemyMonHP` ($CFE6).
pub const W_ENEMY_MON_HP: u16 = 0xCFE6;
/// `wEnemyMonPartyPos` ($CFE8).
pub const W_ENEMY_MON_PARTY_POS: u16 = 0xCFE8;
/// `wEnemyMonBoxLevel` ($CFE8).
pub const W_ENEMY_MON_BOX_LEVEL: u16 = 0xCFE8;
/// `wEnemyMonStatus` ($CFE9).
pub const W_ENEMY_MON_STATUS: u16 = 0xCFE9;
/// `wEnemyMonType` ($CFEA).
pub const W_ENEMY_MON_TYPE: u16 = 0xCFEA;
/// `wEnemyMonType1` ($CFEA).
pub const W_ENEMY_MON_TYPE1: u16 = 0xCFEA;
/// `wEnemyMonType2` ($CFEB).
pub const W_ENEMY_MON_TYPE2: u16 = 0xCFEB;
/// `wEnemyMonCatchRate` ($CFEC).
pub const W_ENEMY_MON_CATCH_RATE: u16 = 0xCFEC;
/// `wEnemyMonMoves` ($CFED).
pub const W_ENEMY_MON_MOVES: u16 = 0xCFED;
/// `wEnemyMonDVs` ($CFF1).
pub const W_ENEMY_MON_DVS: u16 = 0xCFF1;
/// `wEnemyMonLevel` ($CFF3).
pub const W_ENEMY_MON_LEVEL: u16 = 0xCFF3;
/// `wEnemyMonStats` ($CFF4).
pub const W_ENEMY_MON_STATS: u16 = 0xCFF4;
/// `wEnemyMonMaxHP` ($CFF4).
pub const W_ENEMY_MON_MAX_HP: u16 = 0xCFF4;
/// `wEnemyMonAttack` ($CFF6).
pub const W_ENEMY_MON_ATTACK: u16 = 0xCFF6;
/// `wEnemyMonDefense` ($CFF8).
pub const W_ENEMY_MON_DEFENSE: u16 = 0xCFF8;
/// `wEnemyMonSpeed` ($CFFA).
pub const W_ENEMY_MON_SPEED: u16 = 0xCFFA;
/// `wEnemyMonSpecial` ($CFFC).
pub const W_ENEMY_MON_SPECIAL: u16 = 0xCFFC;
/// `wEnemyMonPP` ($CFFE).
pub const W_ENEMY_MON_PP: u16 = 0xCFFE;
/// `wEnemyMonBaseStats` ($D002).
pub const W_ENEMY_MON_BASE_STATS: u16 = 0xD002;
/// `wEnemyMonActualCatchRate` ($D007).
pub const W_ENEMY_MON_ACTUAL_CATCH_RATE: u16 = 0xD007;
/// `wEnemyMonBaseExp` ($D008).
pub const W_ENEMY_MON_BASE_EXP: u16 = 0xD008;
/// `wBattleMonNick` ($D009).
pub const W_BATTLE_MON_NICK: u16 = 0xD009;
/// `wBattleMon` ($D014).
pub const W_BATTLE_MON: u16 = 0xD014;
/// `wBattleMonSpecies` ($D014).
pub const W_BATTLE_MON_SPECIES: u16 = 0xD014;
/// `wBattleMonHP` ($D015).
pub const W_BATTLE_MON_HP: u16 = 0xD015;
/// `wBattleMonPartyPos` ($D017).
pub const W_BATTLE_MON_PARTY_POS: u16 = 0xD017;
/// `wBattleMonBoxLevel` ($D017).
pub const W_BATTLE_MON_BOX_LEVEL: u16 = 0xD017;
/// `wBattleMonStatus` ($D018).
pub const W_BATTLE_MON_STATUS: u16 = 0xD018;
/// `wBattleMonType` ($D019).
pub const W_BATTLE_MON_TYPE: u16 = 0xD019;
/// `wBattleMonType1` ($D019).
pub const W_BATTLE_MON_TYPE1: u16 = 0xD019;
/// `wBattleMonType2` ($D01A).
pub const W_BATTLE_MON_TYPE2: u16 = 0xD01A;
/// `wBattleMonCatchRate` ($D01B).
pub const W_BATTLE_MON_CATCH_RATE: u16 = 0xD01B;
/// `wBattleMonMoves` ($D01C).
pub const W_BATTLE_MON_MOVES: u16 = 0xD01C;
/// `wBattleMonDVs` ($D020).
pub const W_BATTLE_MON_DVS: u16 = 0xD020;
/// `wBattleMonLevel` ($D022).
pub const W_BATTLE_MON_LEVEL: u16 = 0xD022;
/// `wBattleMonStats` ($D023).
pub const W_BATTLE_MON_STATS: u16 = 0xD023;
/// `wBattleMonMaxHP` ($D023).
pub const W_BATTLE_MON_MAX_HP: u16 = 0xD023;
/// `wBattleMonAttack` ($D025).
pub const W_BATTLE_MON_ATTACK: u16 = 0xD025;
/// `wBattleMonDefense` ($D027).
pub const W_BATTLE_MON_DEFENSE: u16 = 0xD027;
/// `wBattleMonSpeed` ($D029).
pub const W_BATTLE_MON_SPEED: u16 = 0xD029;
/// `wBattleMonSpecial` ($D02B).
pub const W_BATTLE_MON_SPECIAL: u16 = 0xD02B;
/// `wBattleMonPP` ($D02D).
pub const W_BATTLE_MON_PP: u16 = 0xD02D;
/// `wTrainerClass` ($D031).
pub const W_TRAINER_CLASS: u16 = 0xD031;
/// `wTrainerPicPointer` ($D033).
pub const W_TRAINER_PIC_POINTER: u16 = 0xD033;
/// `wIsInBattle` ($D057).
pub const W_IS_IN_BATTLE: u16 = 0xD057;
/// `wPartyGainExpFlags` ($D058).
pub const W_PARTY_GAIN_EXP_FLAGS: u16 = 0xD058;
/// `wCurOpponent` ($D059).
pub const W_CUR_OPPONENT: u16 = 0xD059;
/// `wBattleType` ($D05A).
pub const W_BATTLE_TYPE: u16 = 0xD05A;
/// `wDamageMultipliers` ($D05B).
pub const W_DAMAGE_MULTIPLIERS: u16 = 0xD05B;
/// `wLoneAttackNo` ($D05C).
pub const W_LONE_ATTACK_NO: u16 = 0xD05C;
/// `wGymLeaderNo` ($D05C).
pub const W_GYM_LEADER_NO: u16 = 0xD05C;
/// `wAmountMoneyWon` ($D079; 3 bajty BCD; ETAP R24).
pub const W_AMOUNT_MONEY_WON: u16 = 0xD079;
/// `wTrainerBaseMoney` ($D046; 2 bajty BCD; ETAP R24).
pub const W_TRAINER_BASE_MONEY: u16 = 0xD046;
/// `wTrainerName` ($D04A; 13 bajtów; ETAP R24).
pub const W_TRAINER_NAME: u16 = 0xD04A;
/// `wEndBattleWinTextPointer` ($D08C; ETAP R24).
pub const W_END_BATTLE_WIN_TEXT_POINTER: u16 = 0xD08C;
/// `wEndBattleLoseTextPointer` ($D08E; ETAP R24).
pub const W_END_BATTLE_LOSE_TEXT_POINTER: u16 = 0xD08E;
/// `wEndBattleTextRomBank` ($D092; ETAP R24).
pub const W_END_BATTLE_TEXT_ROM_BANK: u16 = 0xD092;
/// `wAIItem` ($CF05; ETAP R24).
pub const W_AI_ITEM: u16 = 0xCF05;
/// `wTypeEffectiveness` ($D11E; ETAP R24).
pub const W_TYPE_EFFECTIVENESS: u16 = 0xD11E;
/// `wEnemyMonOrTrainerClass` ($D713; ETAP R24).
pub const W_ENEMY_MON_OR_TRAINER_CLASS: u16 = 0xD713;
/// `wNPCNumScriptedSteps` ($CF0F; ETAP R24).
pub const W_NPC_NUM_SCRIPTED_STEPS: u16 = 0xCF0F;
/// `wTrainerNo` ($D05D).
pub const W_TRAINER_NO: u16 = 0xD05D;
/// `wCriticalHitOrOHKO` ($D05E).
pub const W_CRITICAL_HIT_OR_OHKO: u16 = 0xD05E;
/// `wMoveMissed` ($D05F).
pub const W_MOVE_MISSED: u16 = 0xD05F;
/// `wBattleStatusData` ($D060).
pub const W_BATTLE_STATUS_DATA: u16 = 0xD060;
/// `wPlayerStatsToDouble` ($D060).
pub const W_PLAYER_STATS_TO_DOUBLE: u16 = 0xD060;
/// `wPlayerStatsToHalve` ($D061).
pub const W_PLAYER_STATS_TO_HALVE: u16 = 0xD061;
/// `wPlayerBattleStatus1` ($D062).
pub const W_PLAYER_BATTLE_STATUS1: u16 = 0xD062;
/// `wPlayerBattleStatus2` ($D063).
pub const W_PLAYER_BATTLE_STATUS2: u16 = 0xD063;
/// `wPlayerBattleStatus3` ($D064).
pub const W_PLAYER_BATTLE_STATUS3: u16 = 0xD064;
/// `wEnemyStatsToDouble` ($D065).
pub const W_ENEMY_STATS_TO_DOUBLE: u16 = 0xD065;
/// `wEnemyStatsToHalve` ($D066).
pub const W_ENEMY_STATS_TO_HALVE: u16 = 0xD066;
/// `wEnemyBattleStatus1` ($D067).
pub const W_ENEMY_BATTLE_STATUS1: u16 = 0xD067;
/// `wEnemyBattleStatus2` ($D068).
pub const W_ENEMY_BATTLE_STATUS2: u16 = 0xD068;
/// `wEnemyBattleStatus3` ($D069).
pub const W_ENEMY_BATTLE_STATUS3: u16 = 0xD069;
/// `wPlayerNumAttacksLeft` ($D06A).
pub const W_PLAYER_NUM_ATTACKS_LEFT: u16 = 0xD06A;
/// `wPlayerConfusedCounter` ($D06B).
pub const W_PLAYER_CONFUSED_COUNTER: u16 = 0xD06B;
/// `wPlayerToxicCounter` ($D06C).
pub const W_PLAYER_TOXIC_COUNTER: u16 = 0xD06C;
/// `wPlayerDisabledMove` ($D06D).
pub const W_PLAYER_DISABLED_MOVE: u16 = 0xD06D;
/// `wEnemyNumAttacksLeft` ($D06F).
pub const W_ENEMY_NUM_ATTACKS_LEFT: u16 = 0xD06F;
/// `wEnemyConfusedCounter` ($D070).
pub const W_ENEMY_CONFUSED_COUNTER: u16 = 0xD070;
/// `wEnemyToxicCounter` ($D071).
pub const W_ENEMY_TOXIC_COUNTER: u16 = 0xD071;
/// `wEnemyDisabledMove` ($D072).
pub const W_ENEMY_DISABLED_MOVE: u16 = 0xD072;
/// `wBattleStatusDataEnd` ($D078).
pub const W_BATTLE_STATUS_DATA_END: u16 = 0xD078;
/// `wEscapedFromBattle` ($D078).
pub const W_ESCAPED_FROM_BATTLE: u16 = 0xD078;
/// `wAnimationID` ($D07C).
pub const W_ANIMATION_ID: u16 = 0xD07C;
/// `wPartyMon1Speed` ($D193; ETAP R19).
pub const W_PARTY_MON1_SPEED: u16 = 0xD193;
/// `wPartyMenuBlkPacket` ($CF2E, $30 bajtów; ETAP R19).
pub const W_PARTY_MENU_BLK_PACKET: u16 = 0xCF2E;
/// `wPartyMons` ($D16B, 6 × 44 bajty; ETAP R19).
pub const W_PARTY_MONS: u16 = 0xD16B;
/// `wPartySpecies` ($D164; ETAP R19).
pub const W_PARTY_SPECIES: u16 = 0xD164;
/// `wPartyMenuHPBarColors` ($CF1F, 6 bajtów; ETAP R19).
pub const W_PARTY_MENU_HP_BAR_COLORS: u16 = 0xCF1F;
/// `wWhichPartyMenuHPBar` ($CF2D; ETAP R19).
pub const W_WHICH_PARTY_MENU_HP_BAR: u16 = 0xCF2D;
/// `wOAMBaseTile` ($CD5B; ETAP R19).
pub const W_OAM_BASE_TILE: u16 = 0xCD5B;
/// `hPartyMonIndex` ($FF8C; ETAP R19).
pub const H_PARTY_MON_INDEX: u16 = 0xFF8C;
/// `wPartyMenuTypeOrMessageID` ($D07D).
pub const W_PARTY_MENU_TYPE_OR_MESSAGE_ID: u16 = 0xD07D;
/// `wLowHealthAlarm` ($D083).
pub const W_LOW_HEALTH_ALARM: u16 = 0xD083;
/// `wOutwardSpiralTileMapPointer` ($D09A).
pub const W_OUTWARD_SPIRAL_TILE_MAP_POINTER: u16 = 0xD09A;
/// `wOutwardSpiralCurrentDirection` ($D09F).
pub const W_OUTWARD_SPIRAL_CURRENT_DIRECTION: u16 = 0xD09F;
/// `wCurSpecies` ($D0B5).
pub const W_CUR_SPECIES: u16 = 0xD0B5;
/// `wMonHBaseStats` ($D0B9).
pub const W_MONH_BASE_STATS: u16 = 0xD0B9;
/// `wMonHTypes` ($D0BE).
pub const W_MONH_TYPES: u16 = 0xD0BE;
/// `wMonHCatchRate` ($D0C0).
pub const W_MONH_CATCH_RATE: u16 = 0xD0C0;
/// `wMonHBaseEXP` ($D0C1).
pub const W_MONH_BASE_EXP: u16 = 0xD0C1;
/// `wMonHSpriteDim` ($D0C2).
pub const W_MONH_SPRITE_DIM: u16 = 0xD0C2;
/// `wMonHFrontSprite` ($D0C3).
pub const W_MONH_FRONT_SPRITE: u16 = 0xD0C3;
/// `wMonHBackSprite` ($D0C5).
pub const W_MONH_BACK_SPRITE: u16 = 0xD0C5;
/// `wMonHMoves` ($D0C7).
pub const W_MONH_MOVES: u16 = 0xD0C7;
/// `wSavedTileAnimations` ($D0D4).
pub const W_SAVED_TILE_ANIMATIONS: u16 = 0xD0D4;
/// `wDamage` ($D0D7).
pub const W_DAMAGE: u16 = 0xD0D7;
/// `wRepelRemainingSteps` ($D0DB).
pub const W_REPEL_REMAINING_STEPS: u16 = 0xD0DB;
/// `wFirstMonsNotOutYet` ($D11D).
pub const W_FIRST_MONS_NOT_OUT_YET: u16 = 0xD11D;
/// `wNamedObjectIndex` ($D11E).
pub const W_NAMED_OBJECT_INDEX: u16 = 0xD11E;
/// `wPokedexNum` ($D11E).
pub const W_POKEDEX_NUM: u16 = 0xD11E;
/// `wForcePlayerToChooseMon` ($D11F).
pub const W_FORCE_PLAYER_TO_CHOOSE_MON: u16 = 0xD11F;
/// `wNumRunAttempts` ($D120).
pub const W_NUM_RUN_ATTEMPTS: u16 = 0xD120;
/// `wEvolutionOccurred` ($D121).
pub const W_EVOLUTION_OCCURRED: u16 = 0xD121;
/// `wTextBoxID` ($D125).
pub const W_TEXT_BOX_ID: u16 = 0xD125;
/// `wCurEnemyLevel` ($D127).
pub const W_CUR_ENEMY_LEVEL: u16 = 0xD127;
/// `wLinkState` ($D12B).
pub const W_LINK_STATE: u16 = 0xD12B;
/// `wNumberOfNoRandomBattleStepsLeft` ($D13C).
pub const W_NUMBER_OF_NO_RANDOM_BATTLE_STEPS_LEFT: u16 = 0xD13C;
/// `wPartyMon1Species` ($D16B).
pub const W_PARTY_MON1_SPECIES: u16 = 0xD16B;
/// `wPartyMon1HP` ($D16C).
pub const W_PARTY_MON1_HP: u16 = 0xD16C;
/// `wPartyMon1Status` ($D16F; ETAP R11).
pub const W_PARTY_MON1_STATUS: u16 = 0xD16F;
/// `wPartyMon1Level` ($D18C).
pub const W_PARTY_MON1_LEVEL: u16 = 0xD18C;
/// `wPartyMonOT` ($D273).
pub const W_PARTY_MON_OT: u16 = 0xD273;
/// `wPartyMonNicks` ($D2B5).
pub const W_PARTY_MON_NICKS: u16 = 0xD2B5;
/// `wPokedexOwned` ($D2F7).
pub const W_POKEDEX_OWNED: u16 = 0xD2F7;
/// `wPokedexSeen` ($D30A).
pub const W_POKEDEX_SEEN: u16 = 0xD30A;
/// `wNumBagItems` ($D31D).
pub const W_NUM_BAG_ITEMS: u16 = 0xD31D;
/// `wBagItems` ($D31E).
pub const W_BAG_ITEMS: u16 = 0xD31E;
/// `wBadgeNumberTile` ($CD3D; ETAP R40) — unia z `wTrainerInfoTextBoxWidthPlus1` i `wWhichTownMapLocation`.
pub const W_BADGE_NUMBER_TILE: u16 = 0xCD3D;
/// `wTrainerInfoTextBoxWidthPlus1` ($CD3D; ETAP R40).
pub const W_TRAINER_INFO_TEXT_BOX_WIDTH_PLUS1: u16 = 0xCD3D;
/// `wWhichTownMapLocation` ($CD3D; ETAP R40).
pub const W_WHICH_TOWN_MAP_LOCATION: u16 = 0xCD3D;
/// `wBadgeNameTile` ($CD3E; ETAP R40) — unia z `wTrainerInfoTextBoxWidth`.
pub const W_BADGE_NAME_TILE: u16 = 0xCD3E;
/// `wTrainerInfoTextBoxWidth` ($CD3E; ETAP R40).
pub const W_TRAINER_INFO_TEXT_BOX_WIDTH: u16 = 0xCD3E;
/// `wBadgeOrFaceTiles` ($CD3F, `NUM_BADGES` + 1 bajtów; ETAP R40) — unia z `wTrainerInfoTextBoxNextRowOffset`.
pub const W_BADGE_OR_FACE_TILES: u16 = 0xCD3F;
/// `wTrainerInfoTextBoxNextRowOffset` ($CD3F; ETAP R40).
pub const W_TRAINER_INFO_TEXT_BOX_NEXT_ROW_OFFSET: u16 = 0xCD3F;
/// `wTempObtainedBadgesBooleans` ($CD49, `NUM_BADGES` bajtów; ETAP R40).
pub const W_TEMP_OBTAINED_BADGES_BOOLEANS: u16 = 0xCD49;
/// `wObtainedBadges` ($D356).
pub const W_OBTAINED_BADGES: u16 = 0xD356;
/// `wLetterPrintingDelayFlags` ($D358).
pub const W_LETTER_PRINTING_DELAY_FLAGS: u16 = 0xD358;
/// `wMapPalOffset` ($D35D).
pub const W_MAP_PAL_OFFSET: u16 = 0xD35D;
/// `wStatusFlags2` ($D72C).
pub const W_STATUS_FLAGS2: u16 = 0xD72C;
/// `wStatusFlags3` ($D72D).
pub const W_STATUS_FLAGS3: u16 = 0xD72D;
/// `wStatusFlags4` ($D72E).
pub const W_STATUS_FLAGS4: u16 = 0xD72E;
/// `wStatusFlags6` ($D732).
pub const W_STATUS_FLAGS6: u16 = 0xD732;
/// `wStatusFlags7` ($D733).
pub const W_STATUS_FLAGS7: u16 = 0xD733;
/// `wGrassRate` ($D887).
pub const W_GRASS_RATE: u16 = 0xD887;
/// `wLinkEnemyTrainerName` ($D887).
pub const W_LINK_ENEMY_TRAINER_NAME: u16 = 0xD887;
/// `wGrassMons` ($D888).
pub const W_GRASS_MONS: u16 = 0xD888;
/// `wEnemyPartyCount` ($D89C).
pub const W_ENEMY_PARTY_COUNT: u16 = 0xD89C;
/// `wEnemyPartySpecies` ($D89D).
pub const W_ENEMY_PARTY_SPECIES: u16 = 0xD89D;
/// `wWaterRate` ($D8A4).
pub const W_WATER_RATE: u16 = 0xD8A4;
/// `wEnemyMons` ($D8A4).
pub const W_ENEMY_MONS: u16 = 0xD8A4;
/// `wWaterMons` ($D8A5).
pub const W_WATER_MONS: u16 = 0xD8A5;
/// `wEnemyMon1HP` ($D8A5).
pub const W_ENEMY_MON1_HP: u16 = 0xD8A5;
/// `wEnemyMon1Status` ($D8A8).
pub const W_ENEMY_MON1_STATUS: u16 = 0xD8A8;
/// `wEnemyMon1Moves` ($D8AC).
pub const W_ENEMY_MON1_MOVES: u16 = 0xD8AC;
/// `wEnemyMonOT` ($D9AC).
pub const W_ENEMY_MON_OT: u16 = 0xD9AC;
/// `wEnemyMonNicks` ($D9EE).
pub const W_ENEMY_MON_NICKS: u16 = 0xD9EE;
/// `wSafariZoneGameOver` ($DA46).
pub const W_SAFARI_ZONE_GAME_OVER: u16 = 0xDA46;
/// `wNumSafariBalls` ($DA47).
pub const W_NUM_SAFARI_BALLS: u16 = 0xDA47;

/// `hBaseTileID` ($FF8B).
pub const H_BASE_TILE_ID: u16 = 0xFF8B;
/// `hOAMTile` ($FF8B).
pub const H_OAM_TILE: u16 = 0xFF8B;
/// `hEnemySpeed` ($FF8D).
pub const H_ENEMY_SPEED: u16 = 0xFF8D;
/// `hProduct` ($FF95).
pub const H_PRODUCT: u16 = 0xFF95;
/// `hDividend` ($FF95).
pub const H_DIVIDEND: u16 = 0xFF95;
/// `hQuotient` ($FF95).
pub const H_QUOTIENT: u16 = 0xFF95;
/// `hMultiplicand` ($FF96).
pub const H_MULTIPLICAND: u16 = 0xFF96;
/// `hMultiplier` ($FF99).
pub const H_MULTIPLIER: u16 = 0xFF99;
/// `hDivisor` ($FF99).
pub const H_DIVISOR: u16 = 0xFF99;
/// `hRemainder` ($FF99).
pub const H_REMAINDER: u16 = 0xFF99;
/// `hDivideBuffer` ($FF9A).
pub const H_DIVIDE_BUFFER: u16 = 0xFF9A;
/// `hWhoseTurn` ($FFF3).
pub const H_WHOSE_TURN: u16 = 0xFFF3;

/// `wAnimationType` ($CC5B).
pub const W_ANIMATION_TYPE: u16 = 0xCC5B;
/// `wAnimPalette` ($CC79).
pub const W_ANIM_PALETTE: u16 = 0xCC79;
/// `wAnimSoundID` ($CF07).
pub const W_ANIM_SOUND_ID: u16 = 0xCF07;
/// `wTempTilesetNumTiles` ($D07D).
pub const W_TEMP_TILESET_NUM_TILES: u16 = 0xD07D;
/// `wFBTileCounter` ($D084).
pub const W_FB_TILE_COUNTER: u16 = 0xD084;
/// `wSubAnimFrameDelay` ($D086).
pub const W_SUB_ANIM_FRAME_DELAY: u16 = 0xD086;
/// `wSubAnimCounter` ($D087).
pub const W_SUB_ANIM_COUNTER: u16 = 0xD087;
/// `wNumFBTiles` ($D089).
pub const W_NUM_FB_TILES: u16 = 0xD089;
/// `wSubAnimTransform` ($D08B).
pub const W_SUB_ANIM_TRANSFORM: u16 = 0xD08B;
/// `wSlideMonDelay` ($D08B).
pub const W_SLIDE_MON_DELAY: u16 = 0xD08B;
/// `wSubAnimAddrPtr` ($D094).
pub const W_SUB_ANIM_ADDR_PTR: u16 = 0xD094;
/// `wSubAnimSubEntryAddr` ($D096).
pub const W_SUB_ANIM_SUB_ENTRY_ADDR: u16 = 0xD096;
/// `wUnusedMoveAnimByte` ($D09B).
pub const W_UNUSED_MOVE_ANIM_BYTE: u16 = 0xD09B;
/// `wFBDestAddr` ($D09C).
pub const W_FB_DEST_ADDR: u16 = 0xD09C;
/// `wFBMode` ($D09E).
pub const W_FB_MODE: u16 = 0xD09E;
/// `wWhichBattleAnimTileset` ($D09F).
pub const W_WHICH_BATTLE_ANIM_TILESET: u16 = 0xD09F;
/// `wTempByteValue` ($D11E).
pub const W_TEMP_BYTE_VALUE: u16 = 0xD11E;

/// `wMoves` ($D0DC).
pub const W_MOVES: u16 = 0xD0DC;
/// `wMovesString` ($D0E1).
pub const W_MOVES_STRING: u16 = 0xD0E1;
/// `wNumMovesMinusOne` ($CD6C).
pub const W_NUM_MOVES_MINUS_ONE: u16 = 0xCD6C;
/// `wMaxPP` ($D11E).
pub const W_MAX_PP: u16 = 0xD11E;
/// `wBattleMenuCurrentPP` ($CD6D).
pub const W_BATTLE_MENU_CURRENT_PP: u16 = 0xCD6D;
/// `wMonDataLocation` ($CC49).
pub const W_MON_DATA_LOCATION: u16 = 0xCC49;
/// `wMoveType` ($D11E).
pub const W_MOVE_TYPE: u16 = 0xD11E;
/// `wHPBarOldHP` ($CEEB).
pub const W_HP_BAR_OLD_HP: u16 = 0xCEEB;
/// `wHPBarNewHP` ($CEED).
pub const W_HP_BAR_NEW_HP: u16 = 0xCEED;
/// `wHPBarMaxHP` ($CEE9).
pub const W_HP_BAR_MAX_HP: u16 = 0xCEE9;
/// `wHPBarDelta` ($CEEF).
pub const W_HP_BAR_DELTA: u16 = 0xCEEF;
/// `wHPBarTempHP` ($CEF0).
pub const W_HP_BAR_TEMP_HP: u16 = 0xCEF0;
/// `wHPBarHPDifference` ($CEFD).
pub const W_HP_BAR_HP_DIFFERENCE: u16 = 0xCEFD;
/// `wMoveGrammar` ($D11E).
pub const W_MOVE_GRAMMAR: u16 = 0xD11E;
/// `wAILayer2Encouragement` ($CCD5).
pub const W_AI_LAYER2_ENCOURAGEMENT: u16 = 0xCCD5;
/// `wMoveData` ($CD6D).
pub const W_MOVE_DATA: u16 = 0xCD6D;
/// `wExpAmountGained` ($CF4B).
pub const W_EXP_AMOUNT_GAINED: u16 = 0xCF4B;
/// `wGainBoostedExp` ($CF4D).
pub const W_GAIN_BOOSTED_EXP: u16 = 0xCF4D;
/// `wPlayerID` ($D359).
pub const W_PLAYER_ID: u16 = 0xD359;
/// `wNameListIndex` ($D0B5).
pub const W_NAME_LIST_INDEX: u16 = 0xD0B5;
/// `wPPUpCountAndMaxPP` ($CD73).
pub const W_PP_UP_COUNT_AND_MAX_PP: u16 = 0xCD73;
/// `wMonIsDisobedient` ($CCED).
pub const W_MON_IS_DISOBEDIENT: u16 = 0xCCED;
/// `wPlayerBideAccumulatedDamage` ($D074).
pub const W_PLAYER_BIDE_ACCUMULATED_DAMAGE: u16 = 0xD074;
/// `wPlayerMonEvasionMod` ($CD1F).
pub const W_PLAYER_MON_EVASION_MOD: u16 = 0xCD1F;
/// `wEnemyMonEvasionMod` ($CD33).
pub const W_ENEMY_MON_EVASION_MOD: u16 = 0xCD33;
/// `wPlayerMonAccuracyMod` ($CD1E).
pub const W_PLAYER_MON_ACCURACY_MOD: u16 = 0xCD1E;
/// `wEnemyMonAccuracyMod` ($CD32).
pub const W_ENEMY_MON_ACCURACY_MOD: u16 = 0xCD32;
/// `wPartyMon1Attack` ($D18F).
pub const W_PARTY_MON1_ATTACK: u16 = 0xD18F;
/// `wPartyMon1OTID` ($D177).
pub const W_PARTY_MON1_OTID: u16 = 0xD177;
/// `hMutateWX` ($FF97).
pub const H_MUTATE_WX: u16 = 0xFF97;
/// `hMutateWY` ($FF96).
pub const H_MUTATE_WY: u16 = 0xFF96;
/// `wStringBuffer` ($CF4B).
pub const W_STRING_BUFFER: u16 = 0xCF4B;
/// `wEnemyMonUnmodifiedAttack` ($CD26).
pub const W_ENEMY_MON_UNMODIFIED_ATTACK: u16 = 0xCD26;
/// `wPlayerMonUnmodifiedAttack` ($CD12).
pub const W_PLAYER_MON_UNMODIFIED_ATTACK: u16 = 0xCD12;
/// `wEnemyMonAttackMod` ($CD2E).
pub const W_ENEMY_MON_ATTACK_MOD: u16 = 0xCD2E;
/// `wPartyMon1Moves` ($D173).
pub const W_PARTY_MON1_MOVES: u16 = 0xD173;
/// `wPartyMon1PP` ($D188).
pub const W_PARTY_MON1_PP: u16 = 0xD188;
/// `wPartyMon1Exp` ($D179).
pub const W_PARTY_MON1_EXP: u16 = 0xD179;
/// `wPartyMon1HPExp` ($D17C).
pub const W_PARTY_MON1_HP_EXP: u16 = 0xD17C;
/// `wPlayerNumHits` ($D074).
pub const W_PLAYER_NUM_HITS: u16 = 0xD074;
/// `wEnemyBideAccumulatedDamage` ($CD05).
pub const W_ENEMY_BIDE_ACCUMULATED_DAMAGE: u16 = 0xCD05;
/// `wEnemyNumHits` ($CD05; unia z `wEnemyBideAccumulatedDamage`, ETAP R13).
pub const W_ENEMY_NUM_HITS: u16 = 0xCD05;
/// `wChargeMoveNum` ($CD3D): ruch ładowany w `ChargeEffect` (ETAP R13).
pub const W_CHARGE_MOVE_NUM: u16 = 0xCD3D;
/// `wLastBlackoutMap` ($D719): mapa powrotu po porażce (ETAP R10).
pub const W_LAST_BLACKOUT_MAP: u16 = 0xD719;
/// `wNormalMaxPPList` ($CD78): PP ruchów bez PP Up (`RestoreBonusPP`).
pub const W_NORMAL_MAX_PP_LIST: u16 = 0xCD78;
/// `wUsingPPUp` ($D11E).
pub const W_USING_PP_UP: u16 = 0xD11E;
/// `wAudioFadeOutControl` ($CFC7).
pub const W_AUDIO_FADE_OUT_CONTROL: u16 = 0xCFC7;
/// `wEnemyMon1PP` ($D8C1): PP pierwszego Pokémona przeciwnika (`IncrementMovePP`, ETAP R14).
pub const W_ENEMY_MON1_PP: u16 = 0xD8C1;
/// `wEnemyMon1` ($D8A4).
pub const W_ENEMY_MON1: u16 = 0xD8A4;
/// `wPartyMon1Defense` ($D191).
pub const W_PARTY_MON1_DEFENSE: u16 = 0xD191;
/// `wPartyMon1Special` ($D195).
pub const W_PARTY_MON1_SPECIAL: u16 = 0xD195;
/// `wLoadedMonSpeedExp` ($CFAF).
pub const W_LOADED_MON_SPEED_EXP: u16 = 0xCFAF;
/// `wCalculateWhoseStats` ($D11E).
pub const W_CALCULATE_WHOSE_STATS: u16 = 0xD11E;

/// `wPayDayMoney` ($CD6D; pieniądze z jednego Pay Day, unia z `wNameBuffer`; ETAP R12).
pub const W_PAY_DAY_MONEY: u16 = 0xCD6D;
/// `wNameBuffer` ($CD6D; ETAP R12).
pub const W_NAME_BUFFER: u16 = 0xCD6D;
/// `wPlayerMoney` ($D347; BCD, 3 bajty; ETAP R12).
pub const W_PLAYER_MONEY: u16 = 0xD347;
/// `wOutOfBattleBlackout` ($D12D; ETAP R12).
pub const W_OUT_OF_BATTLE_BLACKOUT: u16 = 0xD12D;
/// `wDayCareInUse` ($DA48; ETAP R12).
pub const W_DAY_CARE_IN_USE: u16 = 0xDA48;
/// `wDayCareMonExp` ($DA6D; 3 bajty; ETAP R12).
pub const W_DAY_CARE_MON_EXP: u16 = 0xDA6D;
/// `wPlayerSubstituteHP` ($CCD7; ETAP R12).
pub const W_PLAYER_SUBSTITUTE_HP: u16 = 0xCCD7;
/// `wEnemySubstituteHP` ($CCD8; ETAP R12).
pub const W_ENEMY_SUBSTITUTE_HP: u16 = 0xCCD8;
/// `wTempPic` ($C6E8; `PIC_SIZE` kafelków 2bpp, unia z `wOverworldMap`; ETAP R15).
pub const W_TEMP_PIC: u16 = 0xC6E8;
/// `wChangeMonPicEnemyTurnSpecies` ($CEE9; ETAP R15).
pub const W_CHANGE_MON_PIC_ENEMY_TURN_SPECIES: u16 = 0xCEE9;
/// `wChangeMonPicPlayerTurnSpecies` ($CEEA; ETAP R15).
pub const W_CHANGE_MON_PIC_PLAYER_TURN_SPECIES: u16 = 0xCEEA;

/// `wEvoOldSpecies` ($CEE9; ETAP R16).
pub const W_EVO_OLD_SPECIES: u16 = 0xCEE9;
/// `wEvoNewSpecies` ($CEEA; ETAP R16).
pub const W_EVO_NEW_SPECIES: u16 = 0xCEEA;
/// `wEvoMonTileOffset` ($CEEB; ETAP R16).
pub const W_EVO_MON_TILE_OFFSET: u16 = 0xCEEB;
/// `wEvoCancelled` ($CEEC; ETAP R16).
pub const W_EVO_CANCELLED: u16 = 0xCEEC;
/// `wWholeScreenPaletteMonSpecies` ($CF1D; ETAP R16).
pub const W_WHOLE_SCREEN_PALETTE_MON_SPECIES: u16 = 0xCF1D;
/// `wLearnMoveMonName` ($D036; ETAP R16).
pub const W_LEARN_MOVE_MON_NAME: u16 = 0xD036;
/// `wTempMoveNameBuffer` ($D036; ETAP R36).
pub const W_TEMP_MOVE_NAME_BUFFER: u16 = 0xD036;
/// `wTempTMHM` ($D11E; ETAP R36).
pub const W_TEMP_TMHM: u16 = 0xD11E;
/// `wEvoStoneItemID` ($D156; ETAP R36).
pub const W_EVO_STONE_ITEM_ID: u16 = 0xD156;
/// `wEvoDataBuffer` ($CD6D; ETAP R36).
pub const W_EVO_DATA_BUFFER: u16 = 0xCD6D;
/// `wMonHIndex` ($D0B8; ETAP R16).
pub const W_MON_H_INDEX: u16 = 0xD0B8;
/// `wMoveNum` ($D0E0; ETAP R16).
pub const W_MOVE_NUM: u16 = 0xD0E0;
/// `wLoadedMonHPExp` ($CFA9; ETAP R16).
pub const W_LOADED_MON_HP_EXP: u16 = 0xCFA9;
/// `wLoadedMonStats` ($CFBA; ETAP R16).
pub const W_LOADED_MON_STATS: u16 = 0xCFBA;
/// `wBagSavedMenuItem` ($CC2C; ETAP R20).
pub const W_BAG_SAVED_MENU_ITEM: u16 = 0xCC2C;
/// `wListCount` ($D12A; ETAP R20).
pub const W_LIST_COUNT: u16 = 0xD12A;
/// `wUsedItemOnWhichPokemon` ($CF06; ETAP R20).
pub const W_USED_ITEM_ON_WHICH_POKEMON: u16 = 0xCF06;
/// `wListPointer` ($CF8B; ETAP R20).
pub const W_LIST_POINTER: u16 = 0xCF8B;
/// `wPrintItemPrices` ($CF93; ETAP R20).
pub const W_PRINT_ITEM_PRICES: u16 = 0xCF93;
/// `wMaxItemQuantity` ($CF97; ETAP R20).
pub const W_MAX_ITEM_QUANTITY: u16 = 0xCF97;
/// `wIsKeyItem` ($D124; ETAP R20).
pub const W_IS_KEY_ITEM: u16 = 0xD124;
/// `wCurItem` ($CF91; ETAP R20).
pub const W_CUR_ITEM: u16 = 0xCF91;
/// `wPseudoItemID` ($D152; ETAP R20).
pub const W_PSEUDO_ITEM_ID: u16 = 0xD152;
/// `wCapturedMonSpecies` ($D11C; ETAP R20).
pub const W_CAPTURED_MON_SPECIES: u16 = 0xD11C;
/// `hItemPrice` ($FF8B; ETAP R20).
pub const H_ITEM_PRICE: u16 = 0xFF8B;
/// `hSwapItemID` ($FF95; ETAP R20).
pub const H_SWAP_ITEM_ID: u16 = 0xFF95;
/// `hSwapItemQuantity` ($FF96; ETAP R20).
pub const H_SWAP_ITEM_QUANTITY: u16 = 0xFF96;
/// `wItemPrices` ($CF8F; ETAP R20).
pub const W_ITEM_PRICES: u16 = 0xCF8F;
/// `wBoxCount` ($DA80; ETAP R20).
pub const W_BOX_COUNT: u16 = 0xDA80;
/// `hUILayoutFlags` ($FFF6; ETAP R20).
pub const H_UI_LAYOUT_FLAGS: u16 = 0xFFF6;
/// `wSavedListScrollOffset` ($D07E; ETAP R20).
pub const W_SAVED_LIST_SCROLL_OFFSET: u16 = 0xD07E;
/// `hCoins` ($FFA0, 2 bajty BCD; ETAP R37).
pub const H_COINS: u16 = 0xFFA0;
/// `hUnusedCoinsByte` ($FF9F; ETAP R37).
pub const H_UNUSED_COINS_BYTE: u16 = 0xFF9F;
/// `wObtainedHiddenItemsFlags` ($D6F0, 14 bajtów; ETAP R37).
pub const W_OBTAINED_HIDDEN_ITEMS_FLAGS: u16 = 0xD6F0;
/// `wObtainedHiddenCoinsFlags` ($D6FE, 2 bajty; ETAP R37).
pub const W_OBTAINED_HIDDEN_COINS_FLAGS: u16 = 0xD6FE;
/// `wHiddenItemOrCoinsIndex` ($CD41; ETAP R37).
pub const W_HIDDEN_ITEM_OR_COINS_INDEX: u16 = 0xCD41;
/// `wHiddenEventFunctionArgument` ($CD3D; ETAP R37).
pub const W_HIDDEN_EVENT_FUNCTION_ARGUMENT: u16 = 0xCD3D;
/// `hToggleableObjectIndex` ($FFDB; ETAP R37).
pub const H_TOGGLEABLE_OBJECT_INDEX: u16 = 0xFFDB;
/// `wLinkTimeoutCounter` ($CC47; ETAP R37).
pub const W_LINK_TIMEOUT_COUNTER: u16 = 0xCC47;
/// `wUnknownSerialCounter` ($CC47, 2 bajty; ETAP R37).
pub const W_UNKNOWN_SERIAL_COUNTER: u16 = 0xCC47;
/// `hSerialReceiveData` ($FFAD; ETAP R37).
pub const H_SERIAL_RECEIVE_DATA: u16 = 0xFFAD;
/// `hSerialSendData` ($FFAC; ETAP R37).
pub const H_SERIAL_SEND_DATA: u16 = 0xFFAC;
/// `hSerialReceivedNewData` ($FFA9; ETAP R37).
pub const H_SERIAL_RECEIVED_NEW_DATA: u16 = 0xFFA9;
/// `wJigglypuffFacingDirections` ($CD3F, 4 bajty; ETAP R37).
pub const W_JIGGLYPUFF_FACING_DIRECTIONS: u16 = 0xCD3F;
/// `wAddedToParty` ($CCD3; ETAP R37).
pub const W_ADDED_TO_PARTY: u16 = 0xCCD3;
/// `wPriceTemp` ($CD3D, 3 bajty BCD; ETAP R37).
pub const W_PRICE_TEMP: u16 = 0xCD3D;
/// `wPlayerCoins` ($D5A4, 2 bajty BCD; ETAP R37).
pub const W_PLAYER_COINS: u16 = 0xD5A4;
/// `wCurrentBoxNum` ($D5A0; ETAP R37).
pub const W_CURRENT_BOX_NUM: u16 = 0xD5A0;
/// `wFieldMoves` ($CD3D, 4 bajty; ETAP R22).
pub const W_FIELD_MOVES: u16 = 0xCD3D;
/// `wNumFieldMoves` ($CD41; ETAP R22).
pub const W_NUM_FIELD_MOVES: u16 = 0xCD41;
/// `wFieldMovesLeftmostXCoord` ($CD42; ETAP R22).
pub const W_FIELD_MOVES_LEFTMOST_X_COORD: u16 = 0xCD42;
/// `wLastFieldMoveID` ($CD43; ETAP R22).
pub const W_LAST_FIELD_MOVE_ID: u16 = 0xCD43;
/// `wSwappedMenuItem` ($CD3D; ETAP R22).
pub const W_SWAPPED_MENU_ITEM: u16 = 0xCD3D;
/// `wSwitchPartyMonTempBuffer` ($CC97, 44 bajty; ETAP R22).
pub const W_SWITCH_PARTY_MON_TEMP_BUFFER: u16 = 0xCC97;
/// `wStatusScreenCurrentPP` ($CD71; ETAP R22).
pub const W_STATUS_SCREEN_CURRENT_PP: u16 = 0xCD71;
/// `wStatusScreenHPBarColor` ($CF25; ETAP R22).
pub const W_STATUS_SCREEN_HP_BAR_COLOR: u16 = 0xCF25;
/// `hFieldMoveMonMenuTopMenuItemX` ($FFF7; ETAP R22).
pub const H_FIELD_MOVE_MON_MENU_TOP_MENU_ITEM_X: u16 = 0xFFF7;
/// `hSwapTemp` ($FF95, unia z `hSwapItemID`; ETAP R22).
pub const H_SWAP_TEMP: u16 = 0xFF95;
/// `wNumShakes` ($CD3D; ETAP R21).
pub const W_NUM_SHAKES: u16 = 0xCD3D;
/// `wPokeBallAnimData` ($D11E; ETAP R21).
pub const W_POKE_BALL_ANIM_DATA: u16 = 0xD11E;
/// `wPokeBallCaptureCalcTemp` ($D11E; ETAP R21).
pub const W_POKE_BALL_CAPTURE_CALC_TEMP: u16 = 0xD11E;
/// `wBoxMons` ($DA96; ETAP R21).
pub const W_BOX_MONS: u16 = 0xDA96;
/// `wBoxMonOT` ($DD2A; ETAP R21).
pub const W_BOX_MON_OT: u16 = 0xDD2A;
/// `wBoxMonNicks` ($DE06; ETAP R21).
pub const W_BOX_MON_NICKS: u16 = 0xDE06;
/// `wTrainerHeaderPtr` ($DA30; ETAP R25; 2 bajty, starszy pierwszy).
pub const W_TRAINER_HEADER_PTR: u16 = 0xDA30;
/// `wTrainerHeaderFlagBit` ($CC55; ETAP R25).
pub const W_TRAINER_HEADER_FLAG_BIT: u16 = 0xCC55;
/// `wTrainerSpriteOffset` ($CD3D; ETAP R25).
pub const W_TRAINER_SPRITE_OFFSET: u16 = 0xCD3D;
/// `wTrainerEngageDistance` ($CD3E; ETAP R25).
pub const W_TRAINER_ENGAGE_DISTANCE: u16 = 0xCD3E;
/// `wTrainerFacingDirection` ($CD3F; ETAP R25).
pub const W_TRAINER_FACING_DIRECTION: u16 = 0xCD3F;
/// `wTrainerScreenY` ($CD40; ETAP R25).
pub const W_TRAINER_SCREEN_Y: u16 = 0xCD40;
/// `wTrainerScreenX` ($CD41; ETAP R25).
pub const W_TRAINER_SCREEN_X: u16 = 0xCD41;
/// `wEngagedTrainerClass` ($CD2D; ETAP R25).
pub const W_ENGAGED_TRAINER_CLASS: u16 = 0xCD2D;
/// `wEngagedTrainerSet` ($CD2E; ETAP R25).
pub const W_ENGAGED_TRAINER_SET: u16 = 0xCD2E;
/// `wCurMapScript` ($DA39; ETAP R25).
pub const W_CUR_MAP_SCRIPT: u16 = 0xDA39;
/// `wParentMenuItem` ($CCD3; ETAP R38).
pub const W_PARENT_MENU_ITEM: u16 = 0xCCD3;
/// `wMoveMonType` ($CF95; ETAP R38).
pub const W_MOVE_MON_TYPE: u16 = 0xCF95;
/// `wRemoveMonFromBox` ($CF95; ETAP R38).
pub const W_REMOVE_MON_FROM_BOX: u16 = 0xCF95;
/// `wNameListType` ($D0B6; ETAP R38).
pub const W_NAME_LIST_TYPE: u16 = 0xD0B6;
/// `wNumBoxItems` ($D53A; przedmioty w PC, ETAP R38).
pub const W_NUM_BOX_ITEMS: u16 = 0xD53A;
/// `wNumHoFTeams` ($D5A2; ETAP R38).
pub const W_NUM_HOF_TEAMS: u16 = 0xD5A2;
/// `wBoxNumString` ($CD3D, 3 bajty; ETAP R38).
pub const W_BOX_NUM_STRING: u16 = 0xCD3D;
/// `wBoxMonCounts` ($CD3D, 12 bajtów; ETAP R38).
pub const W_BOX_MON_COUNTS: u16 = 0xCD3D;
/// `wChangeBoxSavedMapTextPointer` ($CD3D, 2 bajty; ETAP R38).
pub const W_CHANGE_BOX_SAVED_MAP_TEXT_POINTER: u16 = 0xCD3D;
/// `wPartyCount` ($D163; ETAP R38).
pub const W_PARTY_COUNT: u16 = 0xD163;
/// `wPlayerName` ($D158; ETAP R38).
pub const W_PLAYER_NAME: u16 = 0xD158;
/// `wElevatorWarpMaps` ($CC5B; ETAP R43; unia z `wAnimationType`, 11 par warp/mapa).
pub const W_ELEVATOR_WARP_MAPS: u16 = 0xCC5B;
/// `wInGameTradeGiveMonSpecies` ($CD0F; ETAP R43).
pub const W_IN_GAME_TRADE_GIVE_MON_SPECIES: u16 = 0xCD0F;
/// `wInGameTradeTextPointerTablePointer` ($CD10; ETAP R43; tu numer zestawu tekstów `TRADE_DIALOGSET_*`).
pub const W_IN_GAME_TRADE_TEXT_POINTER_TABLE_POINTER: u16 = 0xCD10;
/// `wInGameTradeTextPointerTableIndex` ($CD12; ETAP R43; `TRADETEXT_*`).
pub const W_IN_GAME_TRADE_TEXT_POINTER_TABLE_INDEX: u16 = 0xCD12;
/// `wInGameTradeGiveMonName` ($CD13; ETAP R43).
pub const W_IN_GAME_TRADE_GIVE_MON_NAME: u16 = 0xCD13;
/// `wInGameTradeReceiveMonName` ($CD1E; ETAP R43).
pub const W_IN_GAME_TRADE_RECEIVE_MON_NAME: u16 = 0xCD1E;
/// `wInGameTradeMonNick` ($CD29; ETAP R43).
pub const W_IN_GAME_TRADE_MON_NICK: u16 = 0xCD29;
/// `wInGameTradeReceiveMonSpecies` ($CD34; ETAP R43).
pub const W_IN_GAME_TRADE_RECEIVE_MON_SPECIES: u16 = 0xCD34;
/// `wWhichTrade` ($CD3D; ETAP R43; unia z `wTradedPlayerMonSpecies`).
pub const W_WHICH_TRADE: u16 = 0xCD3D;
/// `wTradedPlayerMonSpecies` ($CD3D; ETAP R43).
pub const W_TRADED_PLAYER_MON_SPECIES: u16 = 0xCD3D;
/// `wTradedEnemyMonSpecies` ($CD3E; ETAP R43).
pub const W_TRADED_ENEMY_MON_SPECIES: u16 = 0xCD3E;
/// `wTradedPlayerMonOT` ($CD41; ETAP R43).
pub const W_TRADED_PLAYER_MON_OT: u16 = 0xCD41;
/// `wTradedPlayerMonOTID` ($CD4C; ETAP R43).
pub const W_TRADED_PLAYER_MON_OTID: u16 = 0xCD4C;
/// `wTradedEnemyMonOT` ($CD4E; ETAP R43).
pub const W_TRADED_ENEMY_MON_OT: u16 = 0xCD4E;
/// `wTradedEnemyMonOTID` ($CD59; ETAP R43).
pub const W_TRADED_ENEMY_MON_OTID: u16 = 0xCD59;
/// `wMonPartySpriteSpecies` ($CD5D; ETAP R43).
pub const W_MON_PARTY_SPRITE_SPECIES: u16 = 0xCD5D;
/// `wLeftGBMonSpecies` ($CD5E; ETAP R43).
pub const W_LEFT_GB_MON_SPECIES: u16 = 0xCD5E;
/// `wRightGBMonSpecies` ($CD5F; ETAP R43).
pub const W_RIGHT_GB_MON_SPECIES: u16 = 0xCD5F;
/// `wItemList` ($CF7B; ETAP R43; lista `LoadItemList`, 16 bajtów).
pub const W_ITEM_LIST: u16 = 0xCF7B;
/// `wTradedMonMovingRight` ($D08A; ETAP R43).
pub const W_TRADED_MON_MOVING_RIGHT: u16 = 0xD08A;
/// `wLinkCableAnimBulgeToggle` ($D09F; ETAP R43).
pub const W_LINK_CABLE_ANIM_BULGE_TOGGLE: u16 = 0xD09F;
/// `wNewTileBlockID` ($D09F; ETAP R43; unia z `wLinkCableAnimBulgeToggle`).
pub const W_NEW_TILE_BLOCK_ID: u16 = 0xD09F;
/// `wItemListPointer` ($D128; ETAP R43; tu adres `wItemList`).
pub const W_ITEM_LIST_POINTER: u16 = 0xD128;
/// `wPokemonMansion1FCurScript` ($D63A; ETAP R43).
pub const W_POKEMON_MANSION_1F_CUR_SCRIPT: u16 = 0xD63A;
/// `wCompletedInGameTradeFlags` ($D737; ETAP R43; 2 bajty).
pub const W_COMPLETED_IN_GAME_TRADE_FLAGS: u16 = 0xD737;
/// `hRedrawMapViewRowOffset` ($FFBE; ETAP R43).
pub const H_REDRAW_MAP_VIEW_ROW_OFFSET: u16 = 0xFFBE;
/// `wBeatGymFlags` ($D72A; ETAP R43).
pub const W_BEAT_GYM_FLAGS: u16 = 0xD72A;
/// `wOaksAideRewardItemName` ($CC5B; ETAP R44; 13 bajtów).
pub const W_OAKS_AIDE_REWARD_ITEM_NAME: u16 = 0xCC5B;
/// `hOaksAideRequirement` ($FFDB; ETAP R44; unia z `hOaksAideResult`).
pub const H_OAKS_AIDE_REQUIREMENT: u16 = 0xFFDB;
/// `hOaksAideResult` ($FFDB; ETAP R44).
pub const H_OAKS_AIDE_RESULT: u16 = 0xFFDB;
/// `hOaksAideRewardItem` ($FFDC; ETAP R44).
pub const H_OAKS_AIDE_REWARD_ITEM: u16 = 0xFFDC;
/// `hOaksAideNumMonsOwned` ($FFDD; ETAP R44).
pub const H_OAKS_AIDE_NUM_MONS_OWNED: u16 = 0xFFDD;
/// `wGymCityName` ($CF5F; ETAP R44; 17 bajtów).
pub const W_GYM_CITY_NAME: u16 = 0xCF5F;
/// `wGymLeaderName` ($CF70; ETAP R44; 11 bajtów).
pub const W_GYM_LEADER_NAME: u16 = 0xCF70;
/// `wViridianGymCurScript` ($D5FB; ETAP R44).
pub const W_VIRIDIAN_GYM_CUR_SCRIPT: u16 = 0xD5FB;
/// `wMuseum1FCurScript` ($D619; ETAP R44).
pub const W_MUSEUM_1F_CUR_SCRIPT: u16 = 0xD619;
/// `wBillsHouseCurScript` ($D661; ETAP R44).
pub const W_BILLS_HOUSE_CUR_SCRIPT: u16 = 0xD661;
/// `wMenuItemOffset` ($D07C; ETAP R44).
pub const W_MENU_ITEM_OFFSET: u16 = 0xD07C;
/// Wszystkie etykiety modułu z adresami — do [`crate::mem::Gb::address_of`] (stan startowy, kolumny trace'u).
pub const LABELS: &[(&str, u16)] = &[
    ("wFlashScreenLongCounter", W_FLASH_SCREEN_LONG_COUNTER),
    ("wNumShootingBalls", W_NUM_SHOOTING_BALLS),
    ("wSpiralBallsBaseY", W_SPIRAL_BALLS_BASE_Y),
    ("wSpiralBallsBaseX", W_SPIRAL_BALLS_BASE_X),
    ("wFallingObjectMovementByte", W_FALLING_OBJECT_MOVEMENT_BYTE),
    ("wNumFallingObjects", W_NUM_FALLING_OBJECTS),
    ("wUnusedWaterDropletsByte", W_UNUSED_WATER_DROPLETS_BYTE),
    (
        "wSlideMonUpBottomRowLeftTile",
        W_SLIDE_MON_UP_BOTTOM_ROW_LEFT_TILE,
    ),
    ("wSquishMonCurrentDirection", W_SQUISH_MON_CURRENT_DIRECTION),
    ("wDropletTile", W_DROPLET_TILE),
    ("wFallingObjectsMovementData", W_FALLING_OBJECTS_MOVEMENT_DATA),
    ("wTempSCX", W_TEMP_SCX),
    ("wSavedY", W_SAVED_Y),
    ("wChannelCommandPointers", W_CHANNEL_COMMAND_POINTERS),
    ("wChannelReturnAddresses", W_CHANNEL_RETURN_ADDRESSES),
    ("wChannelSoundIDs", W_CHANNEL_SOUND_IDS),
    ("wChannelFlags1", W_CHANNEL_FLAGS1),
    ("wChannelFlags2", W_CHANNEL_FLAGS2),
    ("wChannelNoteDelayCounters", W_CHANNEL_NOTE_DELAY_COUNTERS),
    ("wChannelLoopCounters", W_CHANNEL_LOOP_COUNTERS),
    ("wChannelNoteSpeeds", W_CHANNEL_NOTE_SPEEDS),
    (
        "wChannelNoteDelayCountersFractionalPart",
        W_CHANNEL_NOTE_DELAY_COUNTERS_FRACTIONAL_PART,
    ),
    ("wSfxTempo", W_SFX_TEMPO),
    ("wFrequencyModifier", W_FREQUENCY_MODIFIER),
    ("wTempoModifier", W_TEMPO_MODIFIER),
    ("wTopMenuItemY", W_TOP_MENU_ITEM_Y),
    ("wTopMenuItemX", W_TOP_MENU_ITEM_X),
    ("wCurrentMenuItem", W_CURRENT_MENU_ITEM),
    ("wMaxMenuItem", W_MAX_MENU_ITEM),
    ("wMenuWatchedKeys", W_MENU_WATCHED_KEYS),
    ("wLastMenuItem", W_LAST_MENU_ITEM),
    (
        "wPartyAndBillsPCSavedMenuItem",
        W_PARTY_AND_BILLS_PC_SAVED_MENU_ITEM,
    ),
    ("wBattleAndStartSavedMenuItem", W_BATTLE_AND_START_SAVED_MENU_ITEM),
    ("wPlayerMoveListIndex", W_PLAYER_MOVE_LIST_INDEX),
    ("wPlayerMonNumber", W_PLAYER_MON_NUMBER),
    ("wMenuItemToSwap", W_MENU_ITEM_TO_SWAP),
    ("wListScrollOffset", W_LIST_SCROLL_OFFSET),
    (
        "wSerialExchangeNybbleReceiveData",
        W_SERIAL_EXCHANGE_NYBBLE_RECEIVE_DATA,
    ),
    ("wPredefHL", W_PREDEF_HL),
    ("wBoostExpByExpAll", W_BOOST_EXP_BY_EXP_ALL),
    ("wMiscBattleData", W_MISC_BATTLE_DATA),
    ("wCanEvolveFlags", W_CAN_EVOLVE_FLAGS),
    ("wForceEvolution", W_FORCE_EVOLUTION),
    (
        "wTestBattlePlayerSelectedMove",
        W_TEST_BATTLE_PLAYER_SELECTED_MOVE,
    ),
    ("wMoveMenuType", W_MOVE_MENU_TYPE),
    ("wPlayerSelectedMove", W_PLAYER_SELECTED_MOVE),
    ("wEnemySelectedMove", W_ENEMY_SELECTED_MOVE),
    ("wAICount", W_AI_COUNT),
    ("wLastSwitchInEnemyMonHP", W_LAST_SWITCH_IN_ENEMY_MON_HP),
    ("wTotalPayDayMoney", W_TOTAL_PAY_DAY_MONEY),
    (
        "wTransformedEnemyMonOriginalDVs",
        W_TRANSFORMED_ENEMY_MON_ORIGINAL_DVS,
    ),
    ("wPlayerDisabledMoveNumber", W_PLAYER_DISABLED_MOVE_NUMBER),
    ("wEnemyDisabledMoveNumber", W_ENEMY_DISABLED_MOVE_NUMBER),
    ("wInHandlePlayerMonFainted", W_IN_HANDLE_PLAYER_MON_FAINTED),
    ("wPlayerUsedMove", W_PLAYER_USED_MOVE),
    ("wEnemyUsedMove", W_ENEMY_USED_MOVE),
    ("wEnemyMonMinimized", W_ENEMY_MON_MINIMIZED),
    ("wMoveDidntMiss", W_MOVE_DIDNT_MISS),
    (
        "wPartyFoughtCurrentEnemyFlags",
        W_PARTY_FOUGHT_CURRENT_ENEMY_FLAGS,
    ),
    ("wLowHealthAlarmDisabled", W_LOW_HEALTH_ALARM_DISABLED),
    ("wPlayerMonMinimized", W_PLAYER_MON_MINIMIZED),
    ("wMiscBattleDataEnd", W_MISC_BATTLE_DATA_END),
    ("wPlayerMonUnmodifiedLevel", W_PLAYER_MON_UNMODIFIED_LEVEL),
    ("wPlayerMonStatMods", W_PLAYER_MON_STAT_MODS),
    ("wPlayerMonAttackMod", W_PLAYER_MON_ATTACK_MOD),
    ("wPlayerMonStatModsEnd", W_PLAYER_MON_STAT_MODS_END),
    ("wEnemyMonUnmodifiedLevel", W_ENEMY_MON_UNMODIFIED_LEVEL),
    ("wEnemyMonStatMods", W_ENEMY_MON_STAT_MODS),
    ("wEnemyMonStatModsEnd", W_ENEMY_MON_STAT_MODS_END),
    (
        "wInwardSpiralUpdateScreenCounter",
        W_INWARD_SPIRAL_UPDATE_SCREEN_COUNTER,
    ),
    (
        "wBattleTransitionCopyTilesOffset",
        W_BATTLE_TRANSITION_COPY_TILES_OFFSET,
    ),
    (
        "wBattleTransitionCircleScreenQuadrantY",
        W_BATTLE_TRANSITION_CIRCLE_SCREEN_QUADRANT_Y,
    ),
    (
        "wBattleTransitionCircleScreenQuadrantX",
        W_BATTLE_TRANSITION_CIRCLE_SCREEN_QUADRANT_X,
    ),
    ("wHUDPokeballGfxOffsetX", W_HUD_POKEBALL_GFX_OFFSET_X),
    ("wHUDGraphicsTiles", W_HUD_GRAPHICS_TILES),
    ("wHUDCornerTile", W_HUD_CORNER_TILE),
    ("wHUDTriangleTile", W_HUD_TRIANGLE_TILE),
    (
        "wBattleTransitionSpiralDirection",
        W_BATTLE_TRANSITION_SPIRAL_DIRECTION,
    ),
    (
        "wActionResultOrTookBattleTurn",
        W_ACTION_RESULT_OR_TOOK_BATTLE_TURN,
    ),
    ("wDownscaledMonSize", W_DOWNSCALED_MON_SIZE),
    ("wBuffer", W_BUFFER),
    ("wLearningMovesFromDayCare", W_LEARNING_MOVES_FROM_DAY_CARE),
    ("wBattleResult", W_BATTLE_RESULT),
    ("wPlayerHPBarColor", W_PLAYER_HP_BAR_COLOR),
    ("wEnemyHPBarColor", W_ENEMY_HP_BAR_COLOR),
    ("wCurPartySpecies", W_CUR_PARTY_SPECIES),
    ("wWhichPokemon", W_WHICH_POKEMON),
    ("wHPBarType", W_HP_BAR_TYPE),
    ("wLoadedMon", W_LOADED_MON),
    ("wLoadedMonSpecies", W_LOADED_MON_SPECIES),
    ("wLoadedMonHP", W_LOADED_MON_HP),
    ("wLoadedMonStatus", W_LOADED_MON_STATUS),
    ("wLoadedMonLevel", W_LOADED_MON_LEVEL),
    ("wLoadedMonMaxHP", W_LOADED_MON_MAX_HP),
    ("wEnemyMoveNum", W_ENEMY_MOVE_NUM),
    ("wEnemyMoveEffect", W_ENEMY_MOVE_EFFECT),
    ("wEnemyMovePower", W_ENEMY_MOVE_POWER),
    ("wEnemyMoveType", W_ENEMY_MOVE_TYPE),
    ("wEnemyMoveAccuracy", W_ENEMY_MOVE_ACCURACY),
    ("wEnemyMoveMaxPP", W_ENEMY_MOVE_MAX_PP),
    ("wPlayerMoveNum", W_PLAYER_MOVE_NUM),
    ("wPlayerMoveEffect", W_PLAYER_MOVE_EFFECT),
    ("wPlayerMovePower", W_PLAYER_MOVE_POWER),
    ("wPlayerMoveType", W_PLAYER_MOVE_TYPE),
    ("wPlayerMoveAccuracy", W_PLAYER_MOVE_ACCURACY),
    ("wPlayerMoveMaxPP", W_PLAYER_MOVE_MAX_PP),
    ("wEnemyMonSpecies2", W_ENEMY_MON_SPECIES2),
    ("wBattleMonSpecies2", W_BATTLE_MON_SPECIES2),
    ("wEnemyMonNick", W_ENEMY_MON_NICK),
    ("wEnemyMon", W_ENEMY_MON),
    ("wEnemyMonSpecies", W_ENEMY_MON_SPECIES),
    ("wEnemyMonHP", W_ENEMY_MON_HP),
    ("wEnemyMonPartyPos", W_ENEMY_MON_PARTY_POS),
    ("wEnemyMonBoxLevel", W_ENEMY_MON_BOX_LEVEL),
    ("wEnemyMonStatus", W_ENEMY_MON_STATUS),
    ("wEnemyMonType", W_ENEMY_MON_TYPE),
    ("wEnemyMonType1", W_ENEMY_MON_TYPE1),
    ("wEnemyMonType2", W_ENEMY_MON_TYPE2),
    ("wEnemyMonCatchRate", W_ENEMY_MON_CATCH_RATE),
    ("wEnemyMonMoves", W_ENEMY_MON_MOVES),
    ("wEnemyMonDVs", W_ENEMY_MON_DVS),
    ("wEnemyMonLevel", W_ENEMY_MON_LEVEL),
    ("wEnemyMonStats", W_ENEMY_MON_STATS),
    ("wEnemyMonMaxHP", W_ENEMY_MON_MAX_HP),
    ("wEnemyMonAttack", W_ENEMY_MON_ATTACK),
    ("wEnemyMonDefense", W_ENEMY_MON_DEFENSE),
    ("wEnemyMonSpeed", W_ENEMY_MON_SPEED),
    ("wEnemyMonSpecial", W_ENEMY_MON_SPECIAL),
    ("wEnemyMonPP", W_ENEMY_MON_PP),
    ("wEnemyMonBaseStats", W_ENEMY_MON_BASE_STATS),
    ("wEnemyMonActualCatchRate", W_ENEMY_MON_ACTUAL_CATCH_RATE),
    ("wEnemyMonBaseExp", W_ENEMY_MON_BASE_EXP),
    ("wBattleMonNick", W_BATTLE_MON_NICK),
    ("wBattleMon", W_BATTLE_MON),
    ("wBattleMonSpecies", W_BATTLE_MON_SPECIES),
    ("wBattleMonHP", W_BATTLE_MON_HP),
    ("wBattleMonPartyPos", W_BATTLE_MON_PARTY_POS),
    ("wBattleMonBoxLevel", W_BATTLE_MON_BOX_LEVEL),
    ("wBattleMonStatus", W_BATTLE_MON_STATUS),
    ("wBattleMonType", W_BATTLE_MON_TYPE),
    ("wBattleMonType1", W_BATTLE_MON_TYPE1),
    ("wBattleMonType2", W_BATTLE_MON_TYPE2),
    ("wBattleMonCatchRate", W_BATTLE_MON_CATCH_RATE),
    ("wBattleMonMoves", W_BATTLE_MON_MOVES),
    ("wBattleMonDVs", W_BATTLE_MON_DVS),
    ("wBattleMonLevel", W_BATTLE_MON_LEVEL),
    ("wBattleMonStats", W_BATTLE_MON_STATS),
    ("wBattleMonMaxHP", W_BATTLE_MON_MAX_HP),
    ("wBattleMonAttack", W_BATTLE_MON_ATTACK),
    ("wBattleMonDefense", W_BATTLE_MON_DEFENSE),
    ("wBattleMonSpeed", W_BATTLE_MON_SPEED),
    ("wBattleMonSpecial", W_BATTLE_MON_SPECIAL),
    ("wBattleMonPP", W_BATTLE_MON_PP),
    ("wTrainerClass", W_TRAINER_CLASS),
    ("wTrainerPicPointer", W_TRAINER_PIC_POINTER),
    ("wIsInBattle", W_IS_IN_BATTLE),
    ("wPartyGainExpFlags", W_PARTY_GAIN_EXP_FLAGS),
    ("wCurOpponent", W_CUR_OPPONENT),
    ("wBattleType", W_BATTLE_TYPE),
    ("wDamageMultipliers", W_DAMAGE_MULTIPLIERS),
    ("wLoneAttackNo", W_LONE_ATTACK_NO),
    ("wGymLeaderNo", W_GYM_LEADER_NO),
    ("wTrainerNo", W_TRAINER_NO),
    ("wAmountMoneyWon", W_AMOUNT_MONEY_WON),
    ("wTrainerBaseMoney", W_TRAINER_BASE_MONEY),
    ("wTrainerName", W_TRAINER_NAME),
    ("wEndBattleWinTextPointer", W_END_BATTLE_WIN_TEXT_POINTER),
    ("wEndBattleLoseTextPointer", W_END_BATTLE_LOSE_TEXT_POINTER),
    ("wEndBattleTextRomBank", W_END_BATTLE_TEXT_ROM_BANK),
    ("wAIItem", W_AI_ITEM),
    ("wTypeEffectiveness", W_TYPE_EFFECTIVENESS),
    ("wEnemyMonOrTrainerClass", W_ENEMY_MON_OR_TRAINER_CLASS),
    ("wNPCNumScriptedSteps", W_NPC_NUM_SCRIPTED_STEPS),
    ("wCriticalHitOrOHKO", W_CRITICAL_HIT_OR_OHKO),
    ("wMoveMissed", W_MOVE_MISSED),
    ("wBattleStatusData", W_BATTLE_STATUS_DATA),
    ("wPlayerStatsToDouble", W_PLAYER_STATS_TO_DOUBLE),
    ("wPlayerStatsToHalve", W_PLAYER_STATS_TO_HALVE),
    ("wPlayerBattleStatus1", W_PLAYER_BATTLE_STATUS1),
    ("wPlayerBattleStatus2", W_PLAYER_BATTLE_STATUS2),
    ("wPlayerBattleStatus3", W_PLAYER_BATTLE_STATUS3),
    ("wEnemyStatsToDouble", W_ENEMY_STATS_TO_DOUBLE),
    ("wEnemyStatsToHalve", W_ENEMY_STATS_TO_HALVE),
    ("wEnemyBattleStatus1", W_ENEMY_BATTLE_STATUS1),
    ("wEnemyBattleStatus2", W_ENEMY_BATTLE_STATUS2),
    ("wEnemyBattleStatus3", W_ENEMY_BATTLE_STATUS3),
    ("wPlayerNumAttacksLeft", W_PLAYER_NUM_ATTACKS_LEFT),
    ("wPlayerConfusedCounter", W_PLAYER_CONFUSED_COUNTER),
    ("wPlayerToxicCounter", W_PLAYER_TOXIC_COUNTER),
    ("wPlayerDisabledMove", W_PLAYER_DISABLED_MOVE),
    ("wEnemyNumAttacksLeft", W_ENEMY_NUM_ATTACKS_LEFT),
    ("wEnemyConfusedCounter", W_ENEMY_CONFUSED_COUNTER),
    ("wEnemyToxicCounter", W_ENEMY_TOXIC_COUNTER),
    ("wEnemyDisabledMove", W_ENEMY_DISABLED_MOVE),
    ("wBattleStatusDataEnd", W_BATTLE_STATUS_DATA_END),
    ("wEscapedFromBattle", W_ESCAPED_FROM_BATTLE),
    ("wAnimationID", W_ANIMATION_ID),
    ("wPartyMenuTypeOrMessageID", W_PARTY_MENU_TYPE_OR_MESSAGE_ID),
    ("wPartySpecies", W_PARTY_SPECIES),
    ("wPartyMons", W_PARTY_MONS),
    ("wPartyMenuBlkPacket", W_PARTY_MENU_BLK_PACKET),
    ("wPartyMon1Speed", W_PARTY_MON1_SPEED),
    ("wPartyMenuHPBarColors", W_PARTY_MENU_HP_BAR_COLORS),
    ("wWhichPartyMenuHPBar", W_WHICH_PARTY_MENU_HP_BAR),
    ("wOAMBaseTile", W_OAM_BASE_TILE),
    ("wMonDataLocation", W_MON_DATA_LOCATION),
    ("hPartyMonIndex", H_PARTY_MON_INDEX),
    ("wLowHealthAlarm", W_LOW_HEALTH_ALARM),
    ("wOutwardSpiralTileMapPointer", W_OUTWARD_SPIRAL_TILE_MAP_POINTER),
    (
        "wOutwardSpiralCurrentDirection",
        W_OUTWARD_SPIRAL_CURRENT_DIRECTION,
    ),
    ("wCurSpecies", W_CUR_SPECIES),
    ("wMonHBaseStats", W_MONH_BASE_STATS),
    ("wMonHTypes", W_MONH_TYPES),
    ("wMonHCatchRate", W_MONH_CATCH_RATE),
    ("wMonHBaseEXP", W_MONH_BASE_EXP),
    ("wMonHSpriteDim", W_MONH_SPRITE_DIM),
    ("wMonHFrontSprite", W_MONH_FRONT_SPRITE),
    ("wMonHBackSprite", W_MONH_BACK_SPRITE),
    ("wMonHMoves", W_MONH_MOVES),
    ("wSavedTileAnimations", W_SAVED_TILE_ANIMATIONS),
    ("wDamage", W_DAMAGE),
    ("wRepelRemainingSteps", W_REPEL_REMAINING_STEPS),
    ("wFirstMonsNotOutYet", W_FIRST_MONS_NOT_OUT_YET),
    ("wNamedObjectIndex", W_NAMED_OBJECT_INDEX),
    ("wPokedexNum", W_POKEDEX_NUM),
    ("wForcePlayerToChooseMon", W_FORCE_PLAYER_TO_CHOOSE_MON),
    ("wNumRunAttempts", W_NUM_RUN_ATTEMPTS),
    ("wEvolutionOccurred", W_EVOLUTION_OCCURRED),
    ("wTextBoxID", W_TEXT_BOX_ID),
    ("wCurEnemyLevel", W_CUR_ENEMY_LEVEL),
    ("wLinkState", W_LINK_STATE),
    (
        "wNumberOfNoRandomBattleStepsLeft",
        W_NUMBER_OF_NO_RANDOM_BATTLE_STEPS_LEFT,
    ),
    ("wPartyMon1Species", W_PARTY_MON1_SPECIES),
    ("wPartyMon1HP", W_PARTY_MON1_HP),
    ("wPartyMon1Status", W_PARTY_MON1_STATUS),
    ("wPartyMon1Level", W_PARTY_MON1_LEVEL),
    ("wPartyMonOT", W_PARTY_MON_OT),
    ("wPartyMonNicks", W_PARTY_MON_NICKS),
    ("wPokedexOwned", W_POKEDEX_OWNED),
    ("wPokedexSeen", W_POKEDEX_SEEN),
    ("wNumBagItems", W_NUM_BAG_ITEMS),
    ("wBagItems", W_BAG_ITEMS),
    ("wObtainedBadges", W_OBTAINED_BADGES),
    ("wBadgeNumberTile", W_BADGE_NUMBER_TILE),
    ("wWhichTownMapLocation", W_WHICH_TOWN_MAP_LOCATION),
    ("wBadgeNameTile", W_BADGE_NAME_TILE),
    ("wBadgeOrFaceTiles", W_BADGE_OR_FACE_TILES),
    ("wTempObtainedBadgesBooleans", W_TEMP_OBTAINED_BADGES_BOOLEANS),
    ("wLetterPrintingDelayFlags", W_LETTER_PRINTING_DELAY_FLAGS),
    ("wMapPalOffset", W_MAP_PAL_OFFSET),
    ("wStatusFlags2", W_STATUS_FLAGS2),
    ("wStatusFlags3", W_STATUS_FLAGS3),
    ("wStatusFlags4", W_STATUS_FLAGS4),
    ("wStatusFlags6", W_STATUS_FLAGS6),
    ("wStatusFlags7", W_STATUS_FLAGS7),
    ("wGrassRate", W_GRASS_RATE),
    ("wLinkEnemyTrainerName", W_LINK_ENEMY_TRAINER_NAME),
    ("wGrassMons", W_GRASS_MONS),
    ("wEnemyPartyCount", W_ENEMY_PARTY_COUNT),
    ("wEnemyPartySpecies", W_ENEMY_PARTY_SPECIES),
    ("wWaterRate", W_WATER_RATE),
    ("wEnemyMons", W_ENEMY_MONS),
    ("wWaterMons", W_WATER_MONS),
    ("wEnemyMon1HP", W_ENEMY_MON1_HP),
    ("wEnemyMon1Status", W_ENEMY_MON1_STATUS),
    ("wEnemyMon1Moves", W_ENEMY_MON1_MOVES),
    ("wEnemyMonOT", W_ENEMY_MON_OT),
    ("wEnemyMonNicks", W_ENEMY_MON_NICKS),
    ("wSafariZoneGameOver", W_SAFARI_ZONE_GAME_OVER),
    ("wNumSafariBalls", W_NUM_SAFARI_BALLS),
    ("hBaseTileID", H_BASE_TILE_ID),
    ("hOAMTile", H_OAM_TILE),
    ("hEnemySpeed", H_ENEMY_SPEED),
    ("hProduct", H_PRODUCT),
    ("hDividend", H_DIVIDEND),
    ("hQuotient", H_QUOTIENT),
    ("hMultiplicand", H_MULTIPLICAND),
    ("hMultiplier", H_MULTIPLIER),
    ("hDivisor", H_DIVISOR),
    ("hRemainder", H_REMAINDER),
    ("hDivideBuffer", H_DIVIDE_BUFFER),
    ("hWhoseTurn", H_WHOSE_TURN),
    ("wAnimationType", W_ANIMATION_TYPE),
    ("wAnimPalette", W_ANIM_PALETTE),
    ("wAnimSoundID", W_ANIM_SOUND_ID),
    ("wTempTilesetNumTiles", W_TEMP_TILESET_NUM_TILES),
    ("wFBTileCounter", W_FB_TILE_COUNTER),
    ("wSubAnimFrameDelay", W_SUB_ANIM_FRAME_DELAY),
    ("wSubAnimCounter", W_SUB_ANIM_COUNTER),
    ("wNumFBTiles", W_NUM_FB_TILES),
    ("wSubAnimTransform", W_SUB_ANIM_TRANSFORM),
    ("wSlideMonDelay", W_SLIDE_MON_DELAY),
    ("wSubAnimAddrPtr", W_SUB_ANIM_ADDR_PTR),
    ("wSubAnimSubEntryAddr", W_SUB_ANIM_SUB_ENTRY_ADDR),
    ("wUnusedMoveAnimByte", W_UNUSED_MOVE_ANIM_BYTE),
    ("wFBDestAddr", W_FB_DEST_ADDR),
    ("wFBMode", W_FB_MODE),
    ("wWhichBattleAnimTileset", W_WHICH_BATTLE_ANIM_TILESET),
    ("wTempByteValue", W_TEMP_BYTE_VALUE),
    ("wMoves", W_MOVES),
    ("wMovesString", W_MOVES_STRING),
    ("wNumMovesMinusOne", W_NUM_MOVES_MINUS_ONE),
    ("wMaxPP", W_MAX_PP),
    ("wBattleMenuCurrentPP", W_BATTLE_MENU_CURRENT_PP),
    ("wMoveType", W_MOVE_TYPE),
    ("wHPBarOldHP", W_HP_BAR_OLD_HP),
    ("wHPBarNewHP", W_HP_BAR_NEW_HP),
    ("wHPBarMaxHP", W_HP_BAR_MAX_HP),
    ("wHPBarDelta", W_HP_BAR_DELTA),
    ("wHPBarTempHP", W_HP_BAR_TEMP_HP),
    ("wHPBarHPDifference", W_HP_BAR_HP_DIFFERENCE),
    ("wMoveGrammar", W_MOVE_GRAMMAR),
    ("wAILayer2Encouragement", W_AI_LAYER2_ENCOURAGEMENT),
    ("wMoveData", W_MOVE_DATA),
    ("wExpAmountGained", W_EXP_AMOUNT_GAINED),
    ("wGainBoostedExp", W_GAIN_BOOSTED_EXP),
    ("wPlayerID", W_PLAYER_ID),
    ("wNameListIndex", W_NAME_LIST_INDEX),
    ("wPPUpCountAndMaxPP", W_PP_UP_COUNT_AND_MAX_PP),
    ("wMonIsDisobedient", W_MON_IS_DISOBEDIENT),
    ("wPlayerBideAccumulatedDamage", W_PLAYER_BIDE_ACCUMULATED_DAMAGE),
    ("wPlayerMonEvasionMod", W_PLAYER_MON_EVASION_MOD),
    ("wEnemyMonEvasionMod", W_ENEMY_MON_EVASION_MOD),
    ("wPlayerMonAccuracyMod", W_PLAYER_MON_ACCURACY_MOD),
    ("wEnemyMonAccuracyMod", W_ENEMY_MON_ACCURACY_MOD),
    ("wPartyMon1Attack", W_PARTY_MON1_ATTACK),
    ("wPartyMon1OTID", W_PARTY_MON1_OTID),
    ("hMutateWX", H_MUTATE_WX),
    ("hMutateWY", H_MUTATE_WY),
    ("wStringBuffer", W_STRING_BUFFER),
    ("wEnemyMonUnmodifiedAttack", W_ENEMY_MON_UNMODIFIED_ATTACK),
    ("wPlayerMonUnmodifiedAttack", W_PLAYER_MON_UNMODIFIED_ATTACK),
    ("wEnemyMonAttackMod", W_ENEMY_MON_ATTACK_MOD),
    ("wPartyMon1Moves", W_PARTY_MON1_MOVES),
    ("wPartyMon1PP", W_PARTY_MON1_PP),
    ("wEnemyMon1PP", W_ENEMY_MON1_PP),
    ("wPartyMon1Exp", W_PARTY_MON1_EXP),
    ("wPartyMon1HPExp", W_PARTY_MON1_HP_EXP),
    ("wPlayerNumHits", W_PLAYER_NUM_HITS),
    ("wEnemyBideAccumulatedDamage", W_ENEMY_BIDE_ACCUMULATED_DAMAGE),
    ("wEnemyNumHits", W_ENEMY_NUM_HITS),
    ("wChargeMoveNum", W_CHARGE_MOVE_NUM),
    ("wLastBlackoutMap", W_LAST_BLACKOUT_MAP),
    ("wNormalMaxPPList", W_NORMAL_MAX_PP_LIST),
    ("wUsingPPUp", W_USING_PP_UP),
    ("wAudioFadeOutControl", W_AUDIO_FADE_OUT_CONTROL),
    ("wEnemyMon1", W_ENEMY_MON1),
    ("wPartyMon1Defense", W_PARTY_MON1_DEFENSE),
    ("wPartyMon1Special", W_PARTY_MON1_SPECIAL),
    ("wLoadedMonSpeedExp", W_LOADED_MON_SPEED_EXP),
    ("wCalculateWhoseStats", W_CALCULATE_WHOSE_STATS),
    ("wPayDayMoney", W_PAY_DAY_MONEY),
    ("wNameBuffer", W_NAME_BUFFER),
    ("wPlayerMoney", W_PLAYER_MONEY),
    ("wOutOfBattleBlackout", W_OUT_OF_BATTLE_BLACKOUT),
    ("wDayCareInUse", W_DAY_CARE_IN_USE),
    ("wDayCareMonExp", W_DAY_CARE_MON_EXP),
    ("wPlayerSubstituteHP", W_PLAYER_SUBSTITUTE_HP),
    ("wEnemySubstituteHP", W_ENEMY_SUBSTITUTE_HP),
    ("wTempPic", W_TEMP_PIC),
    (
        "wChangeMonPicEnemyTurnSpecies",
        W_CHANGE_MON_PIC_ENEMY_TURN_SPECIES,
    ),
    (
        "wChangeMonPicPlayerTurnSpecies",
        W_CHANGE_MON_PIC_PLAYER_TURN_SPECIES,
    ),
    ("wEvoOldSpecies", W_EVO_OLD_SPECIES),
    ("wEvoNewSpecies", W_EVO_NEW_SPECIES),
    ("wEvoMonTileOffset", W_EVO_MON_TILE_OFFSET),
    ("wEvoCancelled", W_EVO_CANCELLED),
    (
        "wWholeScreenPaletteMonSpecies",
        W_WHOLE_SCREEN_PALETTE_MON_SPECIES,
    ),
    ("wLearnMoveMonName", W_LEARN_MOVE_MON_NAME),
    ("wTempMoveNameBuffer", W_TEMP_MOVE_NAME_BUFFER),
    ("wTempTMHM", W_TEMP_TMHM),
    ("wEvoStoneItemID", W_EVO_STONE_ITEM_ID),
    ("wEvoDataBuffer", W_EVO_DATA_BUFFER),
    ("wMonHIndex", W_MON_H_INDEX),
    ("wMoveNum", W_MOVE_NUM),
    ("wLoadedMonHPExp", W_LOADED_MON_HP_EXP),
    ("wLoadedMonStats", W_LOADED_MON_STATS),
    ("wBagSavedMenuItem", W_BAG_SAVED_MENU_ITEM),
    ("wListCount", W_LIST_COUNT),
    ("wUsedItemOnWhichPokemon", W_USED_ITEM_ON_WHICH_POKEMON),
    ("wListPointer", W_LIST_POINTER),
    ("wPrintItemPrices", W_PRINT_ITEM_PRICES),
    ("wMaxItemQuantity", W_MAX_ITEM_QUANTITY),
    ("wIsKeyItem", W_IS_KEY_ITEM),
    ("wPseudoItemID", W_PSEUDO_ITEM_ID),
    ("wCapturedMonSpecies", W_CAPTURED_MON_SPECIES),
    ("hItemPrice", H_ITEM_PRICE),
    ("hSwapItemID", H_SWAP_ITEM_ID),
    ("hSwapItemQuantity", H_SWAP_ITEM_QUANTITY),
    ("wItemPrices", W_ITEM_PRICES),
    ("wBoxCount", W_BOX_COUNT),
    ("hCoins", H_COINS),
    ("hUnusedCoinsByte", H_UNUSED_COINS_BYTE),
    ("wObtainedHiddenItemsFlags", W_OBTAINED_HIDDEN_ITEMS_FLAGS),
    ("wObtainedHiddenCoinsFlags", W_OBTAINED_HIDDEN_COINS_FLAGS),
    ("wHiddenItemOrCoinsIndex", W_HIDDEN_ITEM_OR_COINS_INDEX),
    ("wHiddenEventFunctionArgument", W_HIDDEN_EVENT_FUNCTION_ARGUMENT),
    ("hToggleableObjectIndex", H_TOGGLEABLE_OBJECT_INDEX),
    ("wLinkTimeoutCounter", W_LINK_TIMEOUT_COUNTER),
    ("wUnknownSerialCounter", W_UNKNOWN_SERIAL_COUNTER),
    ("hSerialReceiveData", H_SERIAL_RECEIVE_DATA),
    ("hSerialSendData", H_SERIAL_SEND_DATA),
    ("hSerialReceivedNewData", H_SERIAL_RECEIVED_NEW_DATA),
    ("wJigglypuffFacingDirections", W_JIGGLYPUFF_FACING_DIRECTIONS),
    ("wAddedToParty", W_ADDED_TO_PARTY),
    ("wPriceTemp", W_PRICE_TEMP),
    ("wPlayerCoins", W_PLAYER_COINS),
    ("wCurrentBoxNum", W_CURRENT_BOX_NUM),
    ("wParentMenuItem", W_PARENT_MENU_ITEM),
    ("wMoveMonType", W_MOVE_MON_TYPE),
    ("wNameListType", W_NAME_LIST_TYPE),
    ("wNumHoFTeams", W_NUM_HOF_TEAMS),
    ("wFieldMoves", W_FIELD_MOVES),
    ("wNumFieldMoves", W_NUM_FIELD_MOVES),
    ("wFieldMovesLeftmostXCoord", W_FIELD_MOVES_LEFTMOST_X_COORD),
    ("wLastFieldMoveID", W_LAST_FIELD_MOVE_ID),
    ("wSwappedMenuItem", W_SWAPPED_MENU_ITEM),
    ("wSwitchPartyMonTempBuffer", W_SWITCH_PARTY_MON_TEMP_BUFFER),
    ("wStatusScreenCurrentPP", W_STATUS_SCREEN_CURRENT_PP),
    ("wStatusScreenHPBarColor", W_STATUS_SCREEN_HP_BAR_COLOR),
    (
        "hFieldMoveMonMenuTopMenuItemX",
        H_FIELD_MOVE_MON_MENU_TOP_MENU_ITEM_X,
    ),
    ("hSwapTemp", H_SWAP_TEMP),
    ("wNumShakes", W_NUM_SHAKES),
    ("wPokeBallAnimData", W_POKE_BALL_ANIM_DATA),
    ("wPokeBallCaptureCalcTemp", W_POKE_BALL_CAPTURE_CALC_TEMP),
    ("wBoxMons", W_BOX_MONS),
    ("wBoxMonOT", W_BOX_MON_OT),
    ("wBoxMonNicks", W_BOX_MON_NICKS),
    ("wSavedListScrollOffset", W_SAVED_LIST_SCROLL_OFFSET),
    ("wTrainerHeaderPtr", W_TRAINER_HEADER_PTR),
    ("wTrainerHeaderFlagBit", W_TRAINER_HEADER_FLAG_BIT),
    ("wTrainerSpriteOffset", W_TRAINER_SPRITE_OFFSET),
    ("wTrainerEngageDistance", W_TRAINER_ENGAGE_DISTANCE),
    ("wTrainerFacingDirection", W_TRAINER_FACING_DIRECTION),
    ("wTrainerScreenY", W_TRAINER_SCREEN_Y),
    ("wTrainerScreenX", W_TRAINER_SCREEN_X),
    ("wEngagedTrainerClass", W_ENGAGED_TRAINER_CLASS),
    ("wEngagedTrainerSet", W_ENGAGED_TRAINER_SET),
    ("wCurMapScript", W_CUR_MAP_SCRIPT),
    ("wElevatorWarpMaps", W_ELEVATOR_WARP_MAPS),
    ("wInGameTradeGiveMonSpecies", W_IN_GAME_TRADE_GIVE_MON_SPECIES),
    (
        "wInGameTradeTextPointerTablePointer",
        W_IN_GAME_TRADE_TEXT_POINTER_TABLE_POINTER,
    ),
    (
        "wInGameTradeTextPointerTableIndex",
        W_IN_GAME_TRADE_TEXT_POINTER_TABLE_INDEX,
    ),
    ("wInGameTradeGiveMonName", W_IN_GAME_TRADE_GIVE_MON_NAME),
    ("wInGameTradeReceiveMonName", W_IN_GAME_TRADE_RECEIVE_MON_NAME),
    ("wInGameTradeMonNick", W_IN_GAME_TRADE_MON_NICK),
    (
        "wInGameTradeReceiveMonSpecies",
        W_IN_GAME_TRADE_RECEIVE_MON_SPECIES,
    ),
    ("wWhichTrade", W_WHICH_TRADE),
    ("wTradedPlayerMonSpecies", W_TRADED_PLAYER_MON_SPECIES),
    ("wTradedEnemyMonSpecies", W_TRADED_ENEMY_MON_SPECIES),
    ("wTradedPlayerMonOT", W_TRADED_PLAYER_MON_OT),
    ("wTradedPlayerMonOTID", W_TRADED_PLAYER_MON_OTID),
    ("wTradedEnemyMonOT", W_TRADED_ENEMY_MON_OT),
    ("wTradedEnemyMonOTID", W_TRADED_ENEMY_MON_OTID),
    ("wMonPartySpriteSpecies", W_MON_PARTY_SPRITE_SPECIES),
    ("wLeftGBMonSpecies", W_LEFT_GB_MON_SPECIES),
    ("wRightGBMonSpecies", W_RIGHT_GB_MON_SPECIES),
    ("wItemList", W_ITEM_LIST),
    ("wTradedMonMovingRight", W_TRADED_MON_MOVING_RIGHT),
    ("wLinkCableAnimBulgeToggle", W_LINK_CABLE_ANIM_BULGE_TOGGLE),
    ("wNewTileBlockID", W_NEW_TILE_BLOCK_ID),
    ("wItemListPointer", W_ITEM_LIST_POINTER),
    ("wPokemonMansion1FCurScript", W_POKEMON_MANSION_1F_CUR_SCRIPT),
    ("wCompletedInGameTradeFlags", W_COMPLETED_IN_GAME_TRADE_FLAGS),
    ("hRedrawMapViewRowOffset", H_REDRAW_MAP_VIEW_ROW_OFFSET),
    ("wBeatGymFlags", W_BEAT_GYM_FLAGS),
    ("wOaksAideRewardItemName", W_OAKS_AIDE_REWARD_ITEM_NAME),
    ("hOaksAideRequirement", H_OAKS_AIDE_REQUIREMENT),
    ("hOaksAideResult", H_OAKS_AIDE_RESULT),
    ("hOaksAideRewardItem", H_OAKS_AIDE_REWARD_ITEM),
    ("hOaksAideNumMonsOwned", H_OAKS_AIDE_NUM_MONS_OWNED),
    ("wGymCityName", W_GYM_CITY_NAME),
    ("wGymLeaderName", W_GYM_LEADER_NAME),
    ("wViridianGymCurScript", W_VIRIDIAN_GYM_CUR_SCRIPT),
    ("wMuseum1FCurScript", W_MUSEUM_1F_CUR_SCRIPT),
    ("wBillsHouseCurScript", W_BILLS_HOUSE_CUR_SCRIPT),
    ("wMenuItemOffset", W_MENU_ITEM_OFFSET),
];

/// Zmienne kroku skryptów map z trenerami (`w<Mapa>CurScript`, ETAP R25) — w kolejności nazw plików `scripts/`.
pub const TRAINER_MAP_SCRIPT_VARS: &[(&str, u16)] = &[
    ("wCeruleanCaveB1FCurScript", 0xD650),
    ("wMtMoon1FCurScript", 0xD606),
    ("wPokemonTower3FCurScript", 0xD62C),
    ("wPokemonTower4FCurScript", 0xD62D),
    ("wPowerPlantCurScript", 0xD663),
    ("wRockTunnel1FCurScript", 0xD621),
    ("wRockTunnelB1FCurScript", 0xD620),
    ("wRoute10CurScript", 0xD605),
    ("wRoute11CurScript", 0xD623),
    ("wRoute13CurScript", 0xD61A),
    ("wRoute14CurScript", 0xD61B),
    ("wRoute15CurScript", 0xD625),
    ("wRoute17CurScript", 0xD61C),
    ("wRoute18CurScript", 0xD627),
    ("wRoute19CurScript", 0xD61D),
    ("wRoute21CurScript", 0xD61E),
    ("wRoute3CurScript", 0xD5F8),
    ("wRoute4CurScript", 0xD5F9),
    ("wRoute6CurScript", 0xD600),
    ("wRoute8CurScript", 0xD601),
    ("wRoute9CurScript", 0xD604),
    ("wSSAnne1FRoomsCurScript", 0xD608),
    ("wSSAnneB1FRoomsCurScript", 0xD629),
    ("wSSAnneBowCurScript", 0xD617),
    ("wViridianForestCurScript", 0xD618),
];
