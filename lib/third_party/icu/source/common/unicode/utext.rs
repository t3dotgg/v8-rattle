// © 2016 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
//
// ******************************************************************************
//
//   Copyright (C) 2004-2012, International Business Machines
//   Corporation and others.  All Rights Reserved.
//
// ******************************************************************************
//   file name:  utext.h
//   encoding:   UTF-8
//   tab size:   8 (not used)
//   indentation:4
//
//   created on: 2004oct06
//   created by: Markus W. Scherer
//
// From third_party/icu/source/common/unicode/utext.h

use crate::lib::third_party::icu::source::common::unicode::utypes::UErrorCode;

/// *
///  (public)  Function dispatch table for UText.
///            Conceptually very much like a C++ Virtual Function Table.
///            This struct defines the organization of the table.
///            Each text provider implementation must provide an
///             actual table that is initialized with the appropriate functions
///             for the type of text being handled.
///  @stable ICU 3.6
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UTextFuncs {
    /// *
    ///  (public)  Function table size, sizeof(UTextFuncs)
    ///            Intended for use should the table grow to accommodate added
    ///            functions in the future, to allow tests for older format
    ///            function tables that do not contain the extensions.
    ///
    ///            Fields are placed for optimal alignment on
    ///            32/64/128-bit-pointer machines, by normally grouping together
    ///            4 32-bit fields,
    ///            4 pointers,
    ///            2 64-bit fields
    ///            in sequence.
    ///  @stable ICU 3.6
    pub table_size: i32,
    /// *
    ///  (private)  Alignment padding.
    ///             Do not use, reserved for use by the UText framework only.
    ///  @internal
    pub reserved1: i32,
    /// *
    ///  (private)  Alignment padding.
    ///             Do not use, reserved for use by the UText framework only.
    ///  @internal
    pub reserved2: i32,
    /// *
    ///  (private)  Alignment padding.
    ///             Do not use, reserved for use by the UText framework only.
    ///  @internal
    pub reserved3: i32,
    /// *
    /// (public) Function pointer for UTextClone
    ///
    /// @see UTextClone
    /// @stable ICU 3.6
    pub clone: Option<unsafe extern "C" fn(*mut UText, *const UText, i8, *mut UErrorCode) -> *mut UText>,
    /// *
    /// (public) function pointer for UTextLength
    /// May be expensive to compute!
    ///
    /// @see UTextLength
    /// @stable ICU 3.6
    pub native_length: Option<unsafe extern "C" fn(*mut UText) -> isize>,
    /// *
    /// (public) Function pointer for UTextAccess.
    ///
    /// @see UTextAccess
    /// @stable ICU 3.6
    pub access: Option<unsafe extern "C" fn(*mut UText, isize, i8) -> i8>,
    /// *
    /// (public) Function pointer for UTextExtract.
    ///
    /// @see UTextExtract
    /// @stable ICU 3.6
    pub extract: Option<unsafe extern "C" fn(*mut UText, isize, isize, *mut u16, i32, *mut UErrorCode) -> i32>,
    /// *
    /// (public) Function pointer for UTextReplace.
    ///
    /// @see UTextReplace
    /// @stable ICU 3.6
    pub replace: Option<unsafe extern "C" fn(*mut UText, isize, isize, *const u16, i32, *mut UErrorCode) -> i32>,
    /// *
    /// (public) Function pointer for UTextCopy.
    ///
    /// @see UTextCopy
    /// @stable ICU 3.6
    pub copy: Option<unsafe extern "C" fn(*mut UText, isize, isize, isize, i8, *mut UErrorCode)>,
    /// *
    /// (public) Function pointer for UTextMapOffsetToNative.
    ///
    /// @see UTextMapOffsetToNative
    /// @stable ICU 3.6
    pub map_offset_to_native: Option<unsafe extern "C" fn(*const UText) -> isize>,
    /// *
    /// (public) Function pointer for UTextMapNativeIndexToUTF16.
    ///
    /// @see UTextMapNativeIndexToUTF16
    /// @stable ICU 3.6
    pub map_native_index_to_utf16: Option<unsafe extern "C" fn(*const UText, isize) -> i32>,
    /// *
    /// (public) Function pointer for UTextClose.
    ///
    /// @see UTextClose
    /// @stable ICU 3.6
    pub close: Option<unsafe extern "C" fn(*mut UText)>,
    /// *
    /// (private)  Spare function pointer
    /// @internal
    pub spare1: Option<unsafe extern "C" fn(*mut UText)>,
    /// *
    /// (private)  Spare function pointer
    /// @internal
    pub spare2: Option<unsafe extern "C" fn(*mut UText)>,
    /// *
    /// (private)  Spare function pointer
    /// @internal
    pub spare3: Option<unsafe extern "C" fn(*mut UText)>,
}

/// *
///  UText struct.  Provides the interface between the generic UText access code
///                 and the UText provider code that works on specific kinds of
///                 text  (UTF-8, noncontiguous UTF-16, whatever.)
///
///                 Applications that are using predefined types of text providers
///                 to pass text data to ICU services will have no need to view the
///                 internals of the UText structs that they open.
///
/// @stable ICU 3.6
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UText {
    /// *
    ///    (private)  Magic.  Used to help detect when UText functions are handed
    ///                       invalid or uninitialized UText structs.
    ///                       utext_openXYZ() functions take an initialized,
    ///                       but not necessarily open, UText struct as an
    ///                       optional fill-in parameter.  This magic field
    ///                       is used to check for that initialization.
    ///                       Text provider close functions must NOT clear
    ///                       the magic field because that would prevent
    ///                       reuse of the UText struct.
    /// @internal
    pub magic: u32,
    /// *
    ///    (private)  Flags for managing the allocation and freeing of
    ///               memory associated with this UText.
    /// @internal
    pub flags: i32,
    /// *
    /// Text provider properties.  This set of flags is maintained by the
    ///                            text provider implementation.
    /// @stable ICU 3.4
    pub provider_properties: i32,
    /// *
    /// (public) sizeOfStruct=sizeof(UText)
    /// Allows possible backward compatible extension.
    ///
    /// @stable ICU 3.4
    pub size_of_struct: i32,
    // ------ 16 byte alignment boundary -----------
    /// *
    /// (protected) Native index of the first character position following
    ///             the current chunk.
    /// @stable ICU 3.6
    pub chunk_native_limit: isize,
    /// *
    ///  (protected)  Size in bytes of the extra space (pExtra).
    /// @stable ICU 3.4
    pub extra_size: i32,
    /// *
    ///   (protected) The highest chunk offset where native indexing and
    ///   chunk (UTF-16) indexing correspond.  For UTF-16 sources, value
    ///   will be equal to chunkLength.
    ///
    ///   @stable ICU 3.6
    pub native_indexing_limit: i32,
    // ---- 16 byte alignment boundary------
    /// *
    /// (protected) Native index of the first character in the text chunk.
    /// @stable ICU 3.6
    pub chunk_native_start: isize,
    /// *
    /// (protected) Current iteration position within the text chunk (UTF-16 buffer).
    /// This is the index to the character that will be returned by utext_next32().
    /// @stable ICU 3.6
    pub chunk_offset: i32,
    /// *
    /// (protected) Length the text chunk (UTF-16 buffer), in UChars.
    /// @stable ICU 3.6
    pub chunk_length: i32,
    // ---- 16  byte alignment boundary--
    /// *
    /// (protected)  pointer to a chunk of text in UTF-16 format.
    /// May refer either to original storage of the source of the text, or
    /// if conversion was required, to a buffer owned by the UText.
    /// @stable ICU 3.6
    pub chunk_contents: *const u16,
    /// *
    /// (public)     Pointer to Dispatch table for accessing functions for this UText.
    /// @stable ICU 3.6
    pub p_funcs: *const UTextFuncs,
    /// *
    /// (protected)  Pointer to additional space requested by the
    ///              text provider during the utext_open operation.
    /// @stable ICU 3.4
    pub p_extra: *mut rt::c_void,
    /// *
    /// (protected) Pointer to string or text-containing object or similar.
    /// This is the source of the text that this UText is wrapping, in a format
    /// that is known to the text provider functions.
    /// @stable ICU 3.4
    pub context: *const rt::c_void,
    // --- 16 byte alignment boundary---
    /// *
    /// (protected) Pointer fields available for use by the text provider.
    /// Not used by UText common code.
    /// @stable ICU 3.6
    pub p: *const rt::c_void,
    /// *
    /// (protected) Pointer fields available for use by the text provider.
    /// Not used by UText common code.
    /// @stable ICU 3.6
    pub q: *const rt::c_void,
    /// *
    /// (protected) Pointer fields available for use by the text provider.
    /// Not used by UText common code.
    /// @stable ICU 3.6
    pub r: *const rt::c_void,
    /// *
    /// Private field reserved for future use by the UText framework
    ///    itself.  This is not to be touched by the text providers.
    /// @internal ICU 3.4
    pub priv_p: *mut rt::c_void,
    // --- 16 byte alignment boundary---
    /// *
    /// (protected) Integer field reserved for use by the text provider.
    /// Not used by the UText framework, or by the client (user) of the UText.
    /// @stable ICU 3.4
    pub a: isize,
    /// *
    /// (protected) Integer field reserved for use by the text provider.
    /// Not used by the UText framework, or by the client (user) of the UText.
    /// @stable ICU 3.4
    pub b: i32,
    /// *
    /// (protected) Integer field reserved for use by the text provider.
    /// Not used by the UText framework, or by the client (user) of the UText.
    /// @stable ICU 3.4
    pub c: i32,
    // ---- 16 byte alignment boundary----
    /// *
    /// Private field reserved for future use by the UText framework
    ///    itself.  This is not to be touched by the text providers.
    /// @internal ICU 3.4
    pub priv_a: isize,
    /// *
    /// Private field reserved for future use by the UText framework
    ///    itself.  This is not to be touched by the text providers.
    /// @internal ICU 3.4
    pub priv_b: i32,
    /// *
    /// Private field reserved for future use by the UText framework
    ///    itself.  This is not to be touched by the text providers.
    /// @internal ICU 3.4
    pub priv_c: i32,
}
