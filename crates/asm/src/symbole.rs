//! Adresy RAM i banki ROM z `pokered.sym` dla przypiętego commita pokered `3c81434` (`make red`) — potrzebne
//! bez zbudowanego pokered (czysty klon ze skryptu albo przycisku „Pobierz dane gry”). Zgodność z lokalnym
//! `pokered.sym` sprawdza test `symbole_zgodne_z_pokered_sym` w `tests/pokered.rs`.

/// Adresy RAM etykiet z `text_ram`, `text_decimal` i `text_bcd`.
pub const RAM: &[(&str, u16)] = &[
    ("hCoins", 0xFFA0),
    ("hDexRatingNumMonsOwned", 0xFFDC),
    ("hDexRatingNumMonsSeen", 0xFFDB),
    ("hMoney", 0xFF9F),
    ("hOaksAideNumMonsOwned", 0xFFDD),
    ("hOaksAideRequirement", 0xFFDB),
    ("hTextID", 0xFF8C),
    ("wAmountMoneyWon", 0xD079),
    ("wBattleMonNick", 0xD009),
    ("wBoxMonNicks", 0xDE06),
    ("wBoxNumString", 0xCD3D),
    ("wBuffer", 0xCEE9),
    ("wCurEnemyLevel", 0xD127),
    ("wDayCareMonName", 0xDA49),
    ("wDayCareNumLevelsGrown", 0xCD3E),
    ("wDayCareTotalCost", 0xCD3F),
    ("wDexRatingNumMonsOwned", 0xCC5C),
    ("wDexRatingNumMonsSeen", 0xCC5B),
    ("wEnemyMonNick", 0xCFDA),
    ("wEnemyNumHits", 0xCD05),
    ("wExpAmountGained", 0xCF4B),
    ("wGymCityName", 0xCF5F),
    ("wGymLeaderName", 0xCF70),
    ("wHPBarHPDifference", 0xCEFD),
    ("wInGameTradeGiveMonName", 0xCD13),
    ("wInGameTradeReceiveMonName", 0xCD1E),
    ("wLearnMoveMonName", 0xD036),
    ("wLinkEnemyTrainerName", 0xD887),
    ("wNameBuffer", 0xCD6D),
    ("wNameOfPlayerMonToBeTraded", 0xCD3F),
    ("wOaksAideRewardItemName", 0xCC5B),
    ("wPlayerCoins", 0xD5A4),
    ("wPlayerNumHits", 0xD074),
    ("wStringBuffer", 0xCF4B),
    ("wTotalPayDayMoney", 0xCCE5),
    ("wTrainerName", 0xD04A),
];

/// Banki ROM procedur ukrytych obiektów (`hidden_event`) i `Moves`.
pub const BANKS: &[(&str, u8)] = &[
    ("AerodactylFossil", 0x17),
    ("BillsHousePC", 0x07),
    ("CableClubLeftGameboy", 0x08),
    ("CableClubRightGameboy", 0x08),
    ("DisplayOakLabEmailText", 0x07),
    ("DisplayOakLabLeftPoster", 0x07),
    ("DisplayOakLabRightPoster", 0x07),
    ("GymStatues", 0x18),
    ("GymTrashScript", 0x17),
    ("HiddenCoins", 0x1D),
    ("HiddenItems", 0x1D),
    ("ItemNames", 0x01),
    ("KabutopsFossil", 0x17),
    ("Mansion1Script_Switches", 0x11),
    ("Mansion2Script_Switches", 0x14),
    ("Mansion3Script_Switches", 0x14),
    ("Mansion4Script_Switches", 0x14),
    ("MoveNames", 0x2C),
    ("Moves", 0x0E),
    ("OpenPokemonCenterPC", 0x18),
    ("OpenRedsPC", 0x17),
    ("PrintBenchGuyText", 0x18),
    ("PrintBlackboardLinkCableText", 0x17),
    ("PrintBookcaseText", 0x18),
    ("PrintCinnabarQuiz", 0x07),
    ("PrintFightingDojoText", 0x14),
    ("PrintFightingDojoText2", 0x14),
    ("PrintFightingDojoText3", 0x14),
    ("PrintIndigoPlateauHQText", 0x14),
    ("PrintMagazinesText", 0x07),
    ("PrintNewBikeText", 0x07),
    ("PrintNotebookText", 0x14),
    ("PrintRedSNESText", 0x17),
    ("PrintTrashText", 0x17),
    ("Route15GateLeftBinoculars", 0x17),
    ("StartSlotMachine", 0x0D),
];

/// Adres RAM etykiety `name` z [`RAM`].
#[must_use]
pub fn ram(name: &str) -> Option<u16> {
    RAM.iter().find(|(n, _)| *n == name).map(|(_, a)| *a)
}

/// Bank ROM etykiety `name` z [`BANKS`].
#[must_use]
pub fn bank(name: &str) -> Option<u8> {
    BANKS.iter().find(|(n, _)| *n == name).map(|(_, b)| *b)
}
