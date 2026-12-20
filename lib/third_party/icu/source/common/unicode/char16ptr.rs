// © 2017 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/common/unicode/char16ptr.h

use crate::lib::__string::char_traits::char_traits_u16;
use crate::lib::string_view::basic_string_view;

// \endcond

/// *
/// const char16_t * wrapper with implicit conversion from distinct but bit-compatible pointer types.
/// @stable ICU 59
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstChar16Ptr {
    pub p_: *const u16,
}

impl rt::Destroy for ConstChar16Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstChar16Ptr) { ConstChar16Ptr::dtor(this) }
}

impl ConstChar16Ptr {
    /// *
    /// char16_t pointer access via type conversion (e.g., static_cast).
    /// @return the wrapped pointer
    /// @stable ICU 59
    #[inline]
    pub unsafe fn to_u16_ptr(this: *const Self) -> *const u16 { Self::get(this) }

    // \cond

    /// *
    /// Copies the pointer.
    /// @param p pointer
    /// @stable ICU 59
    #[inline]
    pub unsafe fn new(p: *const u16) -> Self { Self { p_: p } }

    /// *
    /// Destructor.
    /// @stable ICU 59
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { rt::atomic_signal_fence(5i32); }

    /// *
    /// Pointer access.
    /// @return the wrapped pointer
    /// @stable ICU 59
    #[inline]
    pub unsafe fn get(this: *const Self) -> *const u16 { (*this).p_ }
}

/// *
/// Converts from const char16_t * to const UChar *.
/// Includes an aliasing barrier if available.
/// @param p pointer
/// @return p as const UChar *
/// @stable ICU 59
#[inline]
pub unsafe fn toUCharPtr(p: *const u16) -> *const u16 {
    rt::atomic_signal_fence(5i32);
    p
}

/// *
/// Pass-through overload.
/// @internal
#[inline]
pub unsafe fn toU16StringView(sv: basic_string_view<u16, char_traits_u16>) -> basic_string_view<u16, char_traits_u16> {
    sv
}

/// *
/// Pass-through overload.
/// @internal
#[inline]
pub unsafe fn toU16StringViewNullable_u16_array_void(
    text: *const [u16; 21],
) -> basic_string_view<u16, char_traits_u16> {
    toU16StringView(basic_string_view::<u16, char_traits_u16>::new_u16_ptr(text as *const u16))
}
