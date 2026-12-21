// © 2017 and later: Unicode, Inc. and others.
// License & terms of use: http://www.unicode.org/copyright.html
//
// From third_party/icu/source/common/unicode/char16ptr.h

use crate::lib::string_view::u16string_view;
use rt::{Place as _, Ptr, Text as _};

// \endcond

/// const char16_t * wrapper with implicit conversion from distinct but bit-compatible pointer types.
/// @stable ICU 59
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstChar16Ptr {
    pub p: Ptr<u16>,
}

impl ConstChar16Ptr {
    /// char16_t pointer access via type conversion (e.g., static_cast).
    /// @return the wrapped pointer
    /// @stable ICU 59
    #[inline]
    pub unsafe fn to_u16_ptr(&self) -> Ptr<u16> { self.get() }
}

impl rt::Destroy for ConstChar16Ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConstChar16Ptr) { ConstChar16Ptr::destroy(&*this) }
}

impl ConstChar16Ptr {
    // \cond

    /// Copies the pointer.
    /// @param p pointer
    /// @stable ICU 59
    #[inline]
    pub unsafe fn new(p: Ptr<u16>) -> Self { Self { p } }

    /// Destructor.
    /// @stable ICU 59
    #[inline]
    pub unsafe fn destroy(&self) { rt::atomic_signal_fence(5i32); }

    /// Pointer access.
    /// @return the wrapped pointer
    /// @stable ICU 59
    #[inline]
    pub unsafe fn get(&self) -> Ptr<u16> { self.p }
}

/// Converts from const char16_t * to const UChar *.
/// Includes an aliasing barrier if available.
/// @param p pointer
/// @return p as const UChar *
/// @stable ICU 59
#[inline]
pub unsafe fn to_u_char_ptr(p: Ptr<u16>) -> Ptr<u16> {
    rt::atomic_signal_fence(5i32);
    p
}

/// Pass-through overload.
/// @internal
#[inline]
pub unsafe fn to_u16_string_view(sv: u16string_view) -> u16string_view { sv }

/// Pass-through overload.
/// @internal
#[inline]
pub unsafe fn to_u16_string_view_nullable(text: Ptr<[u16; 21]>) -> u16string_view {
    to_u16_string_view(u16string_view::from_value(text.cast()))
}
