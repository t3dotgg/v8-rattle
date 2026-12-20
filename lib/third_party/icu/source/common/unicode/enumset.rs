// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// *****************************************************************************
//
//   Copyright (C) 2012,2014 International Business Machines
//   Corporation and others.  All Rights Reserved.
//
// *****************************************************************************
//
// From third_party/icu/source/common/unicode/enumset.h

/// Can't use #ifndef U_HIDE_INTERNAL_API for the entire EnumSet class, needed in .h file declarations */
/// *
/// enum bitset for boolean fields. Similar to Java EnumSet<>.
/// Needs to range check. Used for private instance variables.
/// @internal
/// \cond
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumSet_UDateFormatBooleanAttribute_0_4 {
    pub fBools: u32,
}
