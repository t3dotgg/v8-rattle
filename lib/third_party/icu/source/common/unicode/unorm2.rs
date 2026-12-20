// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
//
//   Copyright (C) 2009-2015, International Business Machines
//   Corporation and others.  All Rights Reserved.
//
// ******************************************************************************
//   file name:  unorm2.h
//   encoding:   UTF-8
//   tab size:   8 (not used)
//   indentation:4
//
//   created on: 2009dec15
//   created by: Markus W. Scherer
//
// From third_party/icu/source/common/unicode/unorm2.h

pub type UNormalization2Mode = u32;
pub const UNORM2_COMPOSE: UNormalization2Mode = 0;
pub const UNORM2_DECOMPOSE: UNormalization2Mode = 1;
pub const UNORM2_FCD: UNormalization2Mode = 2;
pub const UNORM2_COMPOSE_CONTIGUOUS: UNormalization2Mode = 3;

pub type UNormalizationCheckResult = u32;
pub const UNORM_NO: UNormalizationCheckResult = 0;
pub const UNORM_YES: UNormalizationCheckResult = 1;
pub const UNORM_MAYBE: UNormalizationCheckResult = 2;
