// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *********************************************************************
//   Copyright (C) 1997-2016, International Business Machines
//   Corporation and others.  All Rights Reserved.
// *********************************************************************
//
// File USCRIPT.H
//
// Modification History:
//
//   Date        Name        Description
//   07/06/2001    Ram         Creation.
// *****************************************************************************
//
// From third_party/icu/source/common/unicode/uscript.h

pub type UScriptCode = i32;
// Note: UScriptCode constants and their ISO script code comments
// are parsed by preparseucd.py.
// It matches lines like
//    USCRIPT_<Unicode Script value name> = <integer>,  / * <ISO script code> * /

/// * @stable ICU 2.2
pub const USCRIPT_INVALID_CODE: UScriptCode = -1;
/// * @stable ICU 2.2
/// Zyyy
pub const USCRIPT_COMMON: UScriptCode = 0;
/// * @stable ICU 2.2
pub const USCRIPT_INHERITED: UScriptCode = 1;
/// * @stable ICU 2.2
/// Arab
pub const USCRIPT_ARABIC: UScriptCode = 2;
/// * @stable ICU 2.2
/// Armn
pub const USCRIPT_ARMENIAN: UScriptCode = 3;
/// * @stable ICU 2.2
/// Beng
pub const USCRIPT_BENGALI: UScriptCode = 4;
/// * @stable ICU 2.2
/// Bopo
pub const USCRIPT_BOPOMOFO: UScriptCode = 5;
/// * @stable ICU 2.2
/// Cher
pub const USCRIPT_CHEROKEE: UScriptCode = 6;
/// * @stable ICU 2.2
/// Copt
pub const USCRIPT_COPTIC: UScriptCode = 7;
/// * @stable ICU 2.2
/// Cyrl
pub const USCRIPT_CYRILLIC: UScriptCode = 8;
/// * @stable ICU 2.2
/// Dsrt
pub const USCRIPT_DESERET: UScriptCode = 9;
/// * @stable ICU 2.2
/// Deva
pub const USCRIPT_DEVANAGARI: UScriptCode = 10;
/// * @stable ICU 2.2
/// Ethi
pub const USCRIPT_ETHIOPIC: UScriptCode = 11;
/// * @stable ICU 2.2
/// Geor
pub const USCRIPT_GEORGIAN: UScriptCode = 12;
/// * @stable ICU 2.2
/// Goth
pub const USCRIPT_GOTHIC: UScriptCode = 13;
/// * @stable ICU 2.2
/// Grek
pub const USCRIPT_GREEK: UScriptCode = 14;
/// * @stable ICU 2.2
/// Gujr
pub const USCRIPT_GUJARATI: UScriptCode = 15;
/// * @stable ICU 2.2
/// Guru
pub const USCRIPT_GURMUKHI: UScriptCode = 16;
/// * @stable ICU 2.2
/// Hani
pub const USCRIPT_HAN: UScriptCode = 17;
/// * @stable ICU 2.2
/// Hang
pub const USCRIPT_HANGUL: UScriptCode = 18;
/// * @stable ICU 2.2
/// Hebr
pub const USCRIPT_HEBREW: UScriptCode = 19;
/// * @stable ICU 2.2
/// Hira
pub const USCRIPT_HIRAGANA: UScriptCode = 20;
/// * @stable ICU 2.2
/// Knda
pub const USCRIPT_KANNADA: UScriptCode = 21;
/// * @stable ICU 2.2
/// Kana
pub const USCRIPT_KATAKANA: UScriptCode = 22;
/// * @stable ICU 2.2
/// Khmr
pub const USCRIPT_KHMER: UScriptCode = 23;
/// * @stable ICU 2.2
/// Laoo
pub const USCRIPT_LAO: UScriptCode = 24;
/// * @stable ICU 2.2
/// Latn
pub const USCRIPT_LATIN: UScriptCode = 25;
/// * @stable ICU 2.2
/// Mlym
pub const USCRIPT_MALAYALAM: UScriptCode = 26;
/// * @stable ICU 2.2
/// Mong
pub const USCRIPT_MONGOLIAN: UScriptCode = 27;
/// * @stable ICU 2.2
/// Mymr
pub const USCRIPT_MYANMAR: UScriptCode = 28;
/// * @stable ICU 2.2
/// Ogam
pub const USCRIPT_OGHAM: UScriptCode = 29;
/// * @stable ICU 2.2
/// Ital
pub const USCRIPT_OLD_ITALIC: UScriptCode = 30;
/// * @stable ICU 2.2
/// Orya
pub const USCRIPT_ORIYA: UScriptCode = 31;
/// * @stable ICU 2.2
/// Runr
pub const USCRIPT_RUNIC: UScriptCode = 32;
/// * @stable ICU 2.2
/// Sinh
pub const USCRIPT_SINHALA: UScriptCode = 33;
/// * @stable ICU 2.2
/// Syrc
pub const USCRIPT_SYRIAC: UScriptCode = 34;
/// * @stable ICU 2.2
/// Taml
pub const USCRIPT_TAMIL: UScriptCode = 35;
/// * @stable ICU 2.2
/// Telu
pub const USCRIPT_TELUGU: UScriptCode = 36;
/// * @stable ICU 2.2
/// Thaa
pub const USCRIPT_THAANA: UScriptCode = 37;
/// * @stable ICU 2.2
/// Thai
pub const USCRIPT_THAI: UScriptCode = 38;
/// * @stable ICU 2.2
/// Tibt
pub const USCRIPT_TIBETAN: UScriptCode = 39;
/// * Canadian_Aboriginal script. @stable ICU 2.6
/// Cans
pub const USCRIPT_CANADIAN_ABORIGINAL: UScriptCode = 40;
/// * Canadian_Aboriginal script (alias). @stable ICU 2.2
pub const USCRIPT_UCAS: UScriptCode = USCRIPT_CANADIAN_ABORIGINAL;
/// * @stable ICU 2.2
/// Yiii
pub const USCRIPT_YI: UScriptCode = 41;
/// New scripts in Unicode 3.2 */
/// * @stable ICU 2.2
/// Tglg
pub const USCRIPT_TAGALOG: UScriptCode = 42;
/// * @stable ICU 2.2
/// Hano
pub const USCRIPT_HANUNOO: UScriptCode = 43;
/// * @stable ICU 2.2
/// Buhd
pub const USCRIPT_BUHID: UScriptCode = 44;
/// * @stable ICU 2.2
/// Tagb
pub const USCRIPT_TAGBANWA: UScriptCode = 45;
/// New scripts in Unicode 4 */
/// * @stable ICU 2.6
/// Brai
pub const USCRIPT_BRAILLE: UScriptCode = 46;
/// * @stable ICU 2.6
/// Cprt
pub const USCRIPT_CYPRIOT: UScriptCode = 47;
/// * @stable ICU 2.6
/// Limb
pub const USCRIPT_LIMBU: UScriptCode = 48;
/// * @stable ICU 2.6
/// Linb
pub const USCRIPT_LINEAR_B: UScriptCode = 49;
/// * @stable ICU 2.6
/// Osma
pub const USCRIPT_OSMANYA: UScriptCode = 50;
/// * @stable ICU 2.6
/// Shaw
pub const USCRIPT_SHAVIAN: UScriptCode = 51;
/// * @stable ICU 2.6
/// Tale
pub const USCRIPT_TAI_LE: UScriptCode = 52;
/// * @stable ICU 2.6
/// Ugar
pub const USCRIPT_UGARITIC: UScriptCode = 53;
/// * New script code in Unicode 4.0.1 @stable ICU 3.0
/// Hrkt
pub const USCRIPT_KATAKANA_OR_HIRAGANA: UScriptCode = 54;
/// New scripts in Unicode 4.1 */
/// * @stable ICU 3.4
/// Bugi
pub const USCRIPT_BUGINESE: UScriptCode = 55;
/// * @stable ICU 3.4
/// Glag
pub const USCRIPT_GLAGOLITIC: UScriptCode = 56;
/// * @stable ICU 3.4
/// Khar
pub const USCRIPT_KHAROSHTHI: UScriptCode = 57;
/// * @stable ICU 3.4
/// Sylo
pub const USCRIPT_SYLOTI_NAGRI: UScriptCode = 58;
/// * @stable ICU 3.4
/// Talu
pub const USCRIPT_NEW_TAI_LUE: UScriptCode = 59;
/// * @stable ICU 3.4
/// Tfng
pub const USCRIPT_TIFINAGH: UScriptCode = 60;
/// * @stable ICU 3.4
/// Xpeo
pub const USCRIPT_OLD_PERSIAN: UScriptCode = 61;
/// New script codes from Unicode and ISO 15924 */
/// * @stable ICU 3.6
/// Bali
pub const USCRIPT_BALINESE: UScriptCode = 62;
/// * @stable ICU 3.6
/// Batk
pub const USCRIPT_BATAK: UScriptCode = 63;
/// * @stable ICU 3.6
/// Blis
pub const USCRIPT_BLISSYMBOLS: UScriptCode = 64;
/// * @stable ICU 3.6
/// Brah
pub const USCRIPT_BRAHMI: UScriptCode = 65;
/// * @stable ICU 3.6
/// Cham
pub const USCRIPT_CHAM: UScriptCode = 66;
/// * @stable ICU 3.6
/// Cirt
pub const USCRIPT_CIRTH: UScriptCode = 67;
/// * @stable ICU 3.6
/// Cyrs
pub const USCRIPT_OLD_CHURCH_SLAVONIC_CYRILLIC: UScriptCode = 68;
/// * @stable ICU 3.6
/// Egyd
pub const USCRIPT_DEMOTIC_EGYPTIAN: UScriptCode = 69;
/// * @stable ICU 3.6
/// Egyh
pub const USCRIPT_HIERATIC_EGYPTIAN: UScriptCode = 70;
/// * @stable ICU 3.6
/// Egyp
pub const USCRIPT_EGYPTIAN_HIEROGLYPHS: UScriptCode = 71;
/// * @stable ICU 3.6
/// Geok
pub const USCRIPT_KHUTSURI: UScriptCode = 72;
/// * @stable ICU 3.6
/// Hans
pub const USCRIPT_SIMPLIFIED_HAN: UScriptCode = 73;
/// * @stable ICU 3.6
/// Hant
pub const USCRIPT_TRADITIONAL_HAN: UScriptCode = 74;
/// * @stable ICU 3.6
/// Hmng
pub const USCRIPT_PAHAWH_HMONG: UScriptCode = 75;
/// * @stable ICU 3.6
/// Hung
pub const USCRIPT_OLD_HUNGARIAN: UScriptCode = 76;
/// * @stable ICU 3.6
/// Inds
pub const USCRIPT_HARAPPAN_INDUS: UScriptCode = 77;
/// * @stable ICU 3.6
/// Java
pub const USCRIPT_JAVANESE: UScriptCode = 78;
/// * @stable ICU 3.6
/// Kali
pub const USCRIPT_KAYAH_LI: UScriptCode = 79;
/// * @stable ICU 3.6
/// Latf
pub const USCRIPT_LATIN_FRAKTUR: UScriptCode = 80;
/// * @stable ICU 3.6
/// Latg
pub const USCRIPT_LATIN_GAELIC: UScriptCode = 81;
/// * @stable ICU 3.6
/// Lepc
pub const USCRIPT_LEPCHA: UScriptCode = 82;
/// * @stable ICU 3.6
/// Lina
pub const USCRIPT_LINEAR_A: UScriptCode = 83;
/// * @stable ICU 4.6
/// Mand
pub const USCRIPT_MANDAIC: UScriptCode = 84;
/// * @stable ICU 3.6
pub const USCRIPT_MANDAEAN: UScriptCode = USCRIPT_MANDAIC;
/// * @stable ICU 3.6
/// Maya
pub const USCRIPT_MAYAN_HIEROGLYPHS: UScriptCode = 85;
/// * @stable ICU 4.6
/// Mero
pub const USCRIPT_MEROITIC_HIEROGLYPHS: UScriptCode = 86;
/// * @stable ICU 3.6
pub const USCRIPT_MEROITIC: UScriptCode = USCRIPT_MEROITIC_HIEROGLYPHS;
/// * @stable ICU 3.6
/// Nkoo
pub const USCRIPT_NKO: UScriptCode = 87;
/// * @stable ICU 3.6
/// Orkh
pub const USCRIPT_ORKHON: UScriptCode = 88;
/// * @stable ICU 3.6
/// Perm
pub const USCRIPT_OLD_PERMIC: UScriptCode = 89;
/// * @stable ICU 3.6
/// Phag
pub const USCRIPT_PHAGS_PA: UScriptCode = 90;
/// * @stable ICU 3.6
/// Phnx
pub const USCRIPT_PHOENICIAN: UScriptCode = 91;
/// * @stable ICU 52
/// Plrd
pub const USCRIPT_MIAO: UScriptCode = 92;
/// * @stable ICU 3.6
pub const USCRIPT_PHONETIC_POLLARD: UScriptCode = USCRIPT_MIAO;
/// * @stable ICU 3.6
/// Roro
pub const USCRIPT_RONGORONGO: UScriptCode = 93;
/// * @stable ICU 3.6
/// Sara
pub const USCRIPT_SARATI: UScriptCode = 94;
/// * @stable ICU 3.6
/// Syre
pub const USCRIPT_ESTRANGELO_SYRIAC: UScriptCode = 95;
/// * @stable ICU 3.6
/// Syrj
pub const USCRIPT_WESTERN_SYRIAC: UScriptCode = 96;
/// * @stable ICU 3.6
/// Syrn
pub const USCRIPT_EASTERN_SYRIAC: UScriptCode = 97;
/// * @stable ICU 3.6
/// Teng
pub const USCRIPT_TENGWAR: UScriptCode = 98;
/// * @stable ICU 3.6
/// Vaii
pub const USCRIPT_VAI: UScriptCode = 99;
/// * @stable ICU 3.6
/// Visp
pub const USCRIPT_VISIBLE_SPEECH: UScriptCode = 100;
/// * @stable ICU 3.6
/// Xsux
pub const USCRIPT_CUNEIFORM: UScriptCode = 101;
/// * @stable ICU 3.6
/// Zxxx
pub const USCRIPT_UNWRITTEN_LANGUAGES: UScriptCode = 102;
/// * @stable ICU 3.6
pub const USCRIPT_UNKNOWN: UScriptCode = 103;
/// * @stable ICU 3.8
/// Cari
pub const USCRIPT_CARIAN: UScriptCode = 104;
/// * @stable ICU 3.8
/// Jpan
pub const USCRIPT_JAPANESE: UScriptCode = 105;
/// * @stable ICU 3.8
/// Lana
pub const USCRIPT_LANNA: UScriptCode = 106;
/// * @stable ICU 3.8
/// Lyci
pub const USCRIPT_LYCIAN: UScriptCode = 107;
/// * @stable ICU 3.8
/// Lydi
pub const USCRIPT_LYDIAN: UScriptCode = 108;
/// * @stable ICU 3.8
/// Olck
pub const USCRIPT_OL_CHIKI: UScriptCode = 109;
/// * @stable ICU 3.8
/// Rjng
pub const USCRIPT_REJANG: UScriptCode = 110;
/// * @stable ICU 3.8
/// Saur
pub const USCRIPT_SAURASHTRA: UScriptCode = 111;
/// * Sutton SignWriting @stable ICU 3.8
/// Sgnw
pub const USCRIPT_SIGN_WRITING: UScriptCode = 112;
/// * @stable ICU 3.8
/// Sund
pub const USCRIPT_SUNDANESE: UScriptCode = 113;
/// * @stable ICU 3.8
/// Moon
pub const USCRIPT_MOON: UScriptCode = 114;
/// * @stable ICU 3.8
/// Mtei
pub const USCRIPT_MEITEI_MAYEK: UScriptCode = 115;
/// * @stable ICU 4.0
/// Armi
pub const USCRIPT_IMPERIAL_ARAMAIC: UScriptCode = 116;
/// * @stable ICU 4.0
/// Avst
pub const USCRIPT_AVESTAN: UScriptCode = 117;
/// * @stable ICU 4.0
/// Cakm
pub const USCRIPT_CHAKMA: UScriptCode = 118;
/// * @stable ICU 4.0
/// Kore
pub const USCRIPT_KOREAN: UScriptCode = 119;
/// * @stable ICU 4.0
/// Kthi
pub const USCRIPT_KAITHI: UScriptCode = 120;
/// * @stable ICU 4.0
/// Mani
pub const USCRIPT_MANICHAEAN: UScriptCode = 121;
/// * @stable ICU 4.0
/// Phli
pub const USCRIPT_INSCRIPTIONAL_PAHLAVI: UScriptCode = 122;
/// * @stable ICU 4.0
/// Phlp
pub const USCRIPT_PSALTER_PAHLAVI: UScriptCode = 123;
/// * @stable ICU 4.0
/// Phlv
pub const USCRIPT_BOOK_PAHLAVI: UScriptCode = 124;
/// * @stable ICU 4.0
/// Prti
pub const USCRIPT_INSCRIPTIONAL_PARTHIAN: UScriptCode = 125;
/// * @stable ICU 4.0
/// Samr
pub const USCRIPT_SAMARITAN: UScriptCode = 126;
/// * @stable ICU 4.0
/// Tavt
pub const USCRIPT_TAI_VIET: UScriptCode = 127;
/// * @stable ICU 4.0
/// Zmth
pub const USCRIPT_MATHEMATICAL_NOTATION: UScriptCode = 128;
/// * @stable ICU 4.0
/// Zsym
pub const USCRIPT_SYMBOLS: UScriptCode = 129;
/// * @stable ICU 4.4
/// Bamu
pub const USCRIPT_BAMUM: UScriptCode = 130;
/// * @stable ICU 4.4
/// Lisu
pub const USCRIPT_LISU: UScriptCode = 131;
/// * @stable ICU 4.4
/// Nkgb
pub const USCRIPT_NAKHI_GEBA: UScriptCode = 132;
/// * @stable ICU 4.4
/// Sarb
pub const USCRIPT_OLD_SOUTH_ARABIAN: UScriptCode = 133;
/// * @stable ICU 4.6
/// Bass
pub const USCRIPT_BASSA_VAH: UScriptCode = 134;
/// * @stable ICU 54
/// Dupl
pub const USCRIPT_DUPLOYAN: UScriptCode = 135;
/// * @deprecated ICU 54 Typo, use USCRIPT_DUPLOYAN
pub const USCRIPT_DUPLOYAN_SHORTAND: UScriptCode = USCRIPT_DUPLOYAN;
/// * @stable ICU 4.6
/// Elba
pub const USCRIPT_ELBASAN: UScriptCode = 136;
/// * @stable ICU 4.6
/// Gran
pub const USCRIPT_GRANTHA: UScriptCode = 137;
/// * @stable ICU 4.6
/// Kpel
pub const USCRIPT_KPELLE: UScriptCode = 138;
/// * @stable ICU 4.6
/// Loma
pub const USCRIPT_LOMA: UScriptCode = 139;
/// * Mende Kikakui @stable ICU 4.6
/// Mend
pub const USCRIPT_MENDE: UScriptCode = 140;
/// * @stable ICU 4.6
/// Merc
pub const USCRIPT_MEROITIC_CURSIVE: UScriptCode = 141;
/// * @stable ICU 4.6
/// Narb
pub const USCRIPT_OLD_NORTH_ARABIAN: UScriptCode = 142;
/// * @stable ICU 4.6
/// Nbat
pub const USCRIPT_NABATAEAN: UScriptCode = 143;
/// * @stable ICU 4.6
/// Palm
pub const USCRIPT_PALMYRENE: UScriptCode = 144;
/// * @stable ICU 54
/// Sind
pub const USCRIPT_KHUDAWADI: UScriptCode = 145;
/// * @stable ICU 4.6
pub const USCRIPT_SINDHI: UScriptCode = USCRIPT_KHUDAWADI;
/// * @stable ICU 4.6
/// Wara
pub const USCRIPT_WARANG_CITI: UScriptCode = 146;
/// * @stable ICU 4.8
/// Afak
pub const USCRIPT_AFAKA: UScriptCode = 147;
/// * @stable ICU 4.8
/// Jurc
pub const USCRIPT_JURCHEN: UScriptCode = 148;
/// * @stable ICU 4.8
/// Mroo
pub const USCRIPT_MRO: UScriptCode = 149;
/// * @stable ICU 4.8
/// Nshu
pub const USCRIPT_NUSHU: UScriptCode = 150;
/// * @stable ICU 4.8
/// Shrd
pub const USCRIPT_SHARADA: UScriptCode = 151;
/// * @stable ICU 4.8
/// Sora
pub const USCRIPT_SORA_SOMPENG: UScriptCode = 152;
/// * @stable ICU 4.8
/// Takr
pub const USCRIPT_TAKRI: UScriptCode = 153;
/// * @stable ICU 4.8
/// Tang
pub const USCRIPT_TANGUT: UScriptCode = 154;
/// * @stable ICU 4.8
/// Wole
pub const USCRIPT_WOLEAI: UScriptCode = 155;
/// * @stable ICU 49
/// Hluw
pub const USCRIPT_ANATOLIAN_HIEROGLYPHS: UScriptCode = 156;
/// * @stable ICU 49
/// Khoj
pub const USCRIPT_KHOJKI: UScriptCode = 157;
/// * @stable ICU 49
/// Tirh
pub const USCRIPT_TIRHUTA: UScriptCode = 158;
/// * @stable ICU 52
/// Aghb
pub const USCRIPT_CAUCASIAN_ALBANIAN: UScriptCode = 159;
/// * @stable ICU 52
/// Mahj
pub const USCRIPT_MAHAJANI: UScriptCode = 160;
/// * @stable ICU 54
/// Ahom
pub const USCRIPT_AHOM: UScriptCode = 161;
/// * @stable ICU 54
/// Hatr
pub const USCRIPT_HATRAN: UScriptCode = 162;
/// * @stable ICU 54
/// Modi
pub const USCRIPT_MODI: UScriptCode = 163;
/// * @stable ICU 54
/// Mult
pub const USCRIPT_MULTANI: UScriptCode = 164;
/// * @stable ICU 54
/// Pauc
pub const USCRIPT_PAU_CIN_HAU: UScriptCode = 165;
/// * @stable ICU 54
/// Sidd
pub const USCRIPT_SIDDHAM: UScriptCode = 166;
/// * @stable ICU 58
/// Adlm
pub const USCRIPT_ADLAM: UScriptCode = 167;
/// * @stable ICU 58
/// Bhks
pub const USCRIPT_BHAIKSUKI: UScriptCode = 168;
/// * @stable ICU 58
/// Marc
pub const USCRIPT_MARCHEN: UScriptCode = 169;
/// * @stable ICU 58
/// Newa
pub const USCRIPT_NEWA: UScriptCode = 170;
/// * @stable ICU 58
/// Osge
pub const USCRIPT_OSAGE: UScriptCode = 171;
/// * @stable ICU 58
/// Hanb
pub const USCRIPT_HAN_WITH_BOPOMOFO: UScriptCode = 172;
/// * @stable ICU 58
/// Jamo
pub const USCRIPT_JAMO: UScriptCode = 173;
/// * @stable ICU 58
/// Zsye
pub const USCRIPT_SYMBOLS_EMOJI: UScriptCode = 174;
/// * @stable ICU 60
/// Gonm
pub const USCRIPT_MASARAM_GONDI: UScriptCode = 175;
/// * @stable ICU 60
/// Soyo
pub const USCRIPT_SOYOMBO: UScriptCode = 176;
/// * @stable ICU 60
/// Zanb
pub const USCRIPT_ZANABAZAR_SQUARE: UScriptCode = 177;
/// * @stable ICU 62
/// Dogr
pub const USCRIPT_DOGRA: UScriptCode = 178;
/// * @stable ICU 62
/// Gong
pub const USCRIPT_GUNJALA_GONDI: UScriptCode = 179;
/// * @stable ICU 62
/// Maka
pub const USCRIPT_MAKASAR: UScriptCode = 180;
/// * @stable ICU 62
/// Medf
pub const USCRIPT_MEDEFAIDRIN: UScriptCode = 181;
/// * @stable ICU 62
/// Rohg
pub const USCRIPT_HANIFI_ROHINGYA: UScriptCode = 182;
/// * @stable ICU 62
/// Sogd
pub const USCRIPT_SOGDIAN: UScriptCode = 183;
/// * @stable ICU 62
/// Sogo
pub const USCRIPT_OLD_SOGDIAN: UScriptCode = 184;
/// * @stable ICU 64
/// Elym
pub const USCRIPT_ELYMAIC: UScriptCode = 185;
/// * @stable ICU 64
/// Hmnp
pub const USCRIPT_NYIAKENG_PUACHUE_HMONG: UScriptCode = 186;
/// * @stable ICU 64
/// Nand
pub const USCRIPT_NANDINAGARI: UScriptCode = 187;
/// * @stable ICU 64
/// Wcho
pub const USCRIPT_WANCHO: UScriptCode = 188;
/// * @stable ICU 66
/// Chrs
pub const USCRIPT_CHORASMIAN: UScriptCode = 189;
/// * @stable ICU 66
/// Diak
pub const USCRIPT_DIVES_AKURU: UScriptCode = 190;
/// * @stable ICU 66
/// Kits
pub const USCRIPT_KHITAN_SMALL_SCRIPT: UScriptCode = 191;
/// * @stable ICU 66
/// Yezi
pub const USCRIPT_YEZIDI: UScriptCode = 192;
/// * @stable ICU 70
/// Cpmn
pub const USCRIPT_CYPRO_MINOAN: UScriptCode = 193;
/// * @stable ICU 70
/// Ougr
pub const USCRIPT_OLD_UYGHUR: UScriptCode = 194;
/// * @stable ICU 70
/// Tnsa
pub const USCRIPT_TANGSA: UScriptCode = 195;
/// * @stable ICU 70
/// Toto
pub const USCRIPT_TOTO: UScriptCode = 196;
/// * @stable ICU 70
/// Vith
pub const USCRIPT_VITHKUQI: UScriptCode = 197;
/// * @stable ICU 72
/// Kawi
pub const USCRIPT_KAWI: UScriptCode = 198;
/// * @stable ICU 72
/// Nagm
pub const USCRIPT_NAG_MUNDARI: UScriptCode = 199;
/// * @stable ICU 75
/// Aran
pub const USCRIPT_ARABIC_NASTALIQ: UScriptCode = 200;
/// * @stable ICU 76
/// Gara
pub const USCRIPT_GARAY: UScriptCode = 201;
/// * @stable ICU 76
/// Gukh
pub const USCRIPT_GURUNG_KHEMA: UScriptCode = 202;
/// * @stable ICU 76
/// Krai
pub const USCRIPT_KIRAT_RAI: UScriptCode = 203;
/// * @stable ICU 76
/// Onao
pub const USCRIPT_OL_ONAL: UScriptCode = 204;
/// * @stable ICU 76
/// Sunu
pub const USCRIPT_SUNUWAR: UScriptCode = 205;
/// * @stable ICU 76
/// Todr
pub const USCRIPT_TODHRI: UScriptCode = 206;
/// * @stable ICU 76
/// Tutg
pub const USCRIPT_TULU_TIGALARI: UScriptCode = 207;
/// * @stable ICU 78
/// Berf
pub const USCRIPT_BERIA_ERFE: UScriptCode = 208;
/// * @stable ICU 78
/// Sidt
pub const USCRIPT_SIDETIC: UScriptCode = 209;
/// * @stable ICU 78
/// Tayo
pub const USCRIPT_TAI_YO: UScriptCode = 210;
/// * @stable ICU 78
/// Tols
pub const USCRIPT_TOLONG_SIKI: UScriptCode = 211;
/// * @stable ICU 78
/// Hntl
pub const USCRIPT_TRADITIONAL_HAN_WITH_LATIN: UScriptCode = 212;
/// *
/// One more than the highest normal UScriptCode value.
/// The highest value is available via u_getIntPropertyMaxValue(UCHAR_SCRIPT).
///
/// @deprecated ICU 58 The numeric value may change over time, see ICU ticket #12420.
pub const USCRIPT_CODE_LIMIT: UScriptCode = 213;
