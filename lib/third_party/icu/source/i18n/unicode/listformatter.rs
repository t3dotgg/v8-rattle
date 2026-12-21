// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
//
//   Copyright (C) 2012-2016, International Business Machines
//   Corporation and others.  All Rights Reserved.
//
// ******************************************************************************
//   file name:  listformatter.h
//   encoding:   UTF-8
//   tab size:   8 (not used)
//   indentation:4
//
//   created on: 20120426
//   created by: Umesh P. Nair
//
// From third_party/icu/source/i18n/unicode/listformatter.h

use crate::imports::dispose_22;
use crate::lib::third_party::icu::source::common::unicode::uobject::UObject;
use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::FormattedValue;
use crate::opaque::{FormattedListData, ListFormatInternal};
use rt::{Place as _, Ptr, Text as _};

// \endcond

// \file
// \brief C++ API: API for formatting a list.

/// An immutable class containing the result of a list formatting operation.
///
/// Instances of this class are immutable and thread-safe.
///
/// When calling nextPosition():
/// The fields are returned from start to end. The special field category
/// UFIELD_CATEGORY_LIST_SPAN is used to indicate which argument
/// was inserted at the given position. The span category will
/// always occur before the corresponding instance of UFIELD_CATEGORY_LIST
/// in the nextPosition() iterator.
///
/// Not intended for public subclassing.
///
/// @stable ICU 64
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormattedList {
    pub base: FormattedValue,
    pub f_data: Ptr<FormattedListData>,
    pub f_error_code: UErrorCode,
}

rt::derives!(FormattedList, base: FormattedValue);

impl rt::Destroy for FormattedList {
    #[inline(always)]
    unsafe fn destroy(this: *mut FormattedList) { dispose_22(this) }
}

/// An immutable class for formatting a list, using data from CLDR (or supplied
/// separately).
///
/// Example: Input data ["Alice", "Bob", "Charlie", "Delta"] will be formatted
/// as "Alice, Bob, Charlie and Delta" in English.
///
/// The ListFormatter class is not intended for public subclassing.
/// @stable ICU 50
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListFormatter {
    pub base: UObject,
    pub owned: Ptr<ListFormatInternal>,
    pub data: Ptr<ListFormatInternal>,
}

rt::derives!(ListFormatter, base: UObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListFormatterVtable {
    pub destroy: unsafe extern "C" fn(*mut ListFormatter),
    pub delete: unsafe extern "C" fn(*mut ListFormatter),
    pub get_dynamic_class_id: unsafe extern "C" fn(*const ListFormatter) -> *mut rt::c_void,
}
