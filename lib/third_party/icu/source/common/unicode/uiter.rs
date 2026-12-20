// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
//
//   Copyright (C) 2002-2011 International Business Machines
//   Corporation and others.  All Rights Reserved.
//
// ******************************************************************************
//   file name:  uiter.h
//   encoding:   UTF-8
//   tab size:   8 (not used)
//   indentation:4
//
//   created on: 2002jan18
//   created by: Markus W. Scherer
//
// From third_party/icu/source/common/unicode/uiter.h

use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;

pub type UCharIteratorOrigin = u32;
pub const UITER_START: UCharIteratorOrigin = 0;
pub const UITER_CURRENT: UCharIteratorOrigin = 1;
pub const UITER_LIMIT: UCharIteratorOrigin = 2;
pub const UITER_ZERO: UCharIteratorOrigin = 3;
pub const UITER_LENGTH: UCharIteratorOrigin = 4;

/// *
/// C API for code unit iteration.
/// This can be used as a C wrapper around
/// CharacterIterator, Replaceable, or implemented using simple strings, etc.
///
/// There are two roles for using UCharIterator:
///
/// A "provider" sets the necessary function pointers and controls the "protected"
/// fields of the UCharIterator structure. A "provider" passes a UCharIterator
/// into C APIs that need a UCharIterator as an abstract, flexible string interface.
///
/// Implementations of such C APIs are "callers" of UCharIterator functions;
/// they only use the "public" function pointers and never access the "protected"
/// fields directly.
///
/// The current() and next() functions only check the current index against the
/// limit, and previous() only checks the current index against the start,
/// to see if the iterator already reached the end of the iteration range.
///
/// The assumption - in all iterators - is that the index is moved via the API,
/// which means it won't go out of bounds, or the index is modified by
/// user code that knows enough about the iterator implementation to set valid
/// index values.
///
/// UCharIterator functions return code unit values 0..0xffff,
/// or U_SENTINEL if the iteration bounds are reached.
///
/// @stable ICU 2.1
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UCharIterator {
    /// *
    /// (protected) Pointer to string or wrapped object or similar.
    /// Not used by caller.
    /// @stable ICU 2.1
    pub context: *const rt::c_void,
    /// *
    /// (protected) Length of string or similar.
    /// Not used by caller.
    /// @stable ICU 2.1
    pub length: i32,
    /// *
    /// (protected) Start index or similar.
    /// Not used by caller.
    /// @stable ICU 2.1
    pub start: i32,
    /// *
    /// (protected) Current index or similar.
    /// Not used by caller.
    /// @stable ICU 2.1
    pub index: i32,
    /// *
    /// (protected) Limit index or similar.
    /// Not used by caller.
    /// @stable ICU 2.1
    pub limit: i32,
    /// *
    /// (protected) Used by UTF-8 iterators and possibly others.
    /// @stable ICU 2.1
    pub reserved_field: i32,
    /// *
    /// (public) Returns the current position or the
    /// start or limit index of the iteration range.
    ///
    /// @see UCharIteratorGetIndex
    /// @stable ICU 2.1
    pub get_index: Option<unsafe extern "C" fn(*mut UCharIterator, UCharIteratorOrigin) -> i32>,
    /// *
    /// (public) Moves the current position relative to the start or limit of the
    /// iteration range, or relative to the current position itself.
    /// The movement is expressed in numbers of code units forward
    /// or backward by specifying a positive or negative delta.
    ///
    /// @see UCharIteratorMove
    /// @stable ICU 2.1
    pub move_: Option<unsafe extern "C" fn(*mut UCharIterator, i32, UCharIteratorOrigin) -> i32>,
    /// *
    /// (public) Check if current() and next() can still
    /// return another code unit.
    ///
    /// @see UCharIteratorHasNext
    /// @stable ICU 2.1
    pub has_next: Option<unsafe extern "C" fn(*mut UCharIterator) -> i8>,
    /// *
    /// (public) Check if previous() can still return another code unit.
    ///
    /// @see UCharIteratorHasPrevious
    /// @stable ICU 2.1
    pub has_previous: Option<unsafe extern "C" fn(*mut UCharIterator) -> i8>,
    /// *
    /// (public) Return the code unit at the current position,
    /// or U_SENTINEL if there is none (index is at the limit).
    ///
    /// @see UCharIteratorCurrent
    /// @stable ICU 2.1
    pub current: Option<unsafe extern "C" fn(*mut UCharIterator) -> i32>,
    /// *
    /// (public) Return the code unit at the current index and increment
    /// the index (post-increment, like s[i++]),
    /// or return U_SENTINEL if there is none (index is at the limit).
    ///
    /// @see UCharIteratorNext
    /// @stable ICU 2.1
    pub next: Option<unsafe extern "C" fn(*mut UCharIterator) -> i32>,
    /// *
    /// (public) Decrement the index and return the code unit from there
    /// (pre-decrement, like s[--i]),
    /// or return U_SENTINEL if there is none (index is at the start).
    ///
    /// @see UCharIteratorPrevious
    /// @stable ICU 2.1
    pub previous: Option<unsafe extern "C" fn(*mut UCharIterator) -> i32>,
    /// *
    /// (public) Reserved for future use. Currently NULL.
    ///
    /// @see UCharIteratorReserved
    /// @stable ICU 2.1
    pub reserved_fn: Option<unsafe extern "C" fn(*mut UCharIterator, i32) -> i32>,
    /// *
    /// (public) Return the state of the iterator, to be restored later with setState().
    /// This function pointer is NULL if the iterator does not implement it.
    ///
    /// @see UCharIteratorGet
    /// @stable ICU 2.6
    pub get_state: Option<unsafe extern "C" fn(*const UCharIterator) -> u32>,
    /// *
    /// (public) Restore the iterator state from the state word from a call
    /// to getState().
    /// This function pointer is NULL if the iterator does not implement it.
    ///
    /// @see UCharIteratorSet
    /// @stable ICU 2.6
    pub set_state: Option<unsafe extern "C" fn(*mut UCharIterator, u32, *mut UErrorCode)>,
}
