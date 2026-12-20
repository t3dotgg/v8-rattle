// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/bit-field-group.h

use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_6, BitField, BitFieldCompilationState, BitFieldDisposableStackState,
    BitFieldJSDisplayNamesFallback, BitFieldJSPluralRulesType, BitFieldJSRelativeTimeFormatNumeric,
    BitFieldLanguageDisplay, BitFieldU32_6_3, Decode, Update,
};
use crate::src::common::globals::LanguageMode;
use crate::src::objects::api_callbacks::{AccessorInfoFlags, New};
use crate::src::objects::feedback_vector::FeedbackVectorFlags;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_display_names::{JSDisplayNamesFallback, JSDisplayNamesFlags, LanguageDisplay};
use crate::src::objects::js_disposable_stack::{DisposableStackState, JSDisposableStackBaseStatus};
use crate::src::objects::js_duration_format::{DisplayFlags, FieldStyle, JSDurationFormatDisplay, StyleFlags};
use crate::src::objects::js_plural_rules::{JSPluralRulesFlags, JSPluralRulesType};
use crate::src::objects::js_relative_time_format::{JSRelativeTimeFormatFlags, JSRelativeTimeFormatNumeric};
use crate::src::objects::property_details::PropertyAttributes;
use crate::src::objects::script::{ScriptCompilationState, ScriptFlags};
use crate::src::objects::templates::FunctionTemplateInfoFlags;

/// Base class for a struct that holds a base::BitField chain and is used as the
/// type of the object member storing those bits:
///
///   class Map {
///     struct Bits1 : BitFieldGroup<Bits1, uint8_t> {
///       using BitFieldGroup::BitFieldGroup;
///       using IsCallableBit = First<bool, 1>;
///       using IsUndetectableBit = IsCallableBit::Next<bool, 1>;
///       BIT_FIELD_GROUP_ACCESSORS(is_callable, IsCallableBit)
///       BIT_FIELD_GROUP_ACCESSORS(is_undetectable, IsUndetectableBit)
///     };
///     std::atomic<Bits1> bit_field;
///   };
///
/// Metagen recognizes members of such types and records the chain in the
/// layout JSON, from which Torque derives (or verifies) the corresponding
/// bitfield struct. Naming and layout requirements:
///  - Every type alias in the struct must be a base::BitField; they are read in
///    declaration order. Fields may overlap, but must fit the storage.
///  - The Torque field name is the alias name without its Bit/Bits suffix, in
///    snake_case (IsCallableBit -> is_callable). The getter names follow the
///    same convention.
///  - The Torque struct name is the C++ name with the enclosing class names
///    prepended (Map::Bits1 -> MapBits1).
///
/// Implicit conversions to and from U support Bit::decode(bit_field()) and
/// set_bit_field(Bit::update(bit_field(), v)). get<Bit>() reads a field;
/// with<Bit>(v) returns a copy with that field updated. The caller must store
/// the updated copy back to the member. value() returns the underlying integer.
///
/// Use SmiBitFieldMember<Group> for groups stored as Smis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup<Derived, U> {
    pub value: U,
    pub _of: std::marker::PhantomData<Derived>,
}

impl<Derived: Copy> BitFieldGroup<Derived, u32> {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.value }

    #[inline]
    pub unsafe fn value(self) -> u32 { self.value }

    #[inline]
    pub unsafe fn with_i32<const N: i32, const M: i32, const K: u32, const L: u32, const N2: i32>(
        self,
        value: i32,
    ) -> Derived
    where
        Derived: New<u32>,
    {
        <Derived as New<u32>>::new(<BitField<i32, N, M>>::update_u32_i32::<K, L, N2>(self.value, value))
    }

    #[inline]
    pub unsafe fn with_u32<const N: i32, const M: i32, const K: u32, const L: u32, const N2: i32>(
        self,
        value: u32,
    ) -> Derived
    where
        Derived: New<u32>,
    {
        <Derived as New<u32>>::new(BitField::<u32, N, M, u32>::update_u32_u32::<K, L, N2>(self.value, value))
    }

    #[inline]
    pub unsafe fn with_language_mode<const N: i32, const M: u32, const K: i32>(self, value: LanguageMode) -> Derived
    where
        Derived: New<u32>,
    {
        <Derived as New<u32>>::new(<BitField<LanguageMode, N, 1>>::update_u32_language_mode::<M, K>(self.value, value))
    }
}

impl<Derived: Copy> BitFieldGroup<Derived, u8> {
    #[inline]
    pub unsafe fn new_2() -> Self { Self { value: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.value }
}

impl BitFieldGroup<FeedbackVectorFlags, u16> {
    #[inline]
    pub unsafe fn new_feedback_vector_flags() -> Self { Self { value: 0, _of: std::marker::PhantomData } }
}

impl<Derived: Copy, U: Copy> BitFieldGroup<Derived, U> {
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn from_value(value: U) -> Self { Self { value, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32, const M: i32, const K: u32, const L: i32, const N2: u8, const N2_2: u16>(
        self,
    ) -> T
    where
        BitField<T, N, M, U>: Decode<U, T, K, L, N2, N2_2>,
    {
        <BitField<T, N, M, U> as Decode<U, T, K, L, N2, N2_2>>::decode(self.value)
    }

    #[inline]
    pub unsafe fn with<
        T: Copy,
        const N: i32,
        const M: i32,
        const K: u32,
        const L: i32,
        const N2: u8,
        const N2_2: u8,
        const N2_3: u16,
    >(
        self,
        value: T,
    ) -> Derived
    where
        Derived: New<U>,
        BitField<T, N, M, U>: Update<U, T, K, L, 0, N2, N2_2, N2_3>,
    {
        <Derived as New<U>>::new(<BitField<T, N, M, U> as Update<U, T, K, L, 0, N2, N2_2, N2_3>>::update(
            self.value, value,
        ))
    }
}

impl BitFieldGroup<AccessorInfoFlags, u32> {
    #[inline]
    pub unsafe fn with_property_attributes(self, value: PropertyAttributes) -> AccessorInfoFlags {
        AccessorInfoFlags::from_u32(BitFieldU32_6_3::update_u32_property_attributes::<
            { BitFieldU32_6_3::MASK_PROPERTY_ATTRIBUTES },
            { BIT_FIELD_SHIFT_6 },
        >(self.value, value))
    }
}

impl BitFieldGroup<FunctionTemplateInfoFlags, u32> {
    #[inline]
    pub unsafe fn with_instance_type<const N: i32, const M: u32, const K: i32>(
        self,
        value: InstanceType,
    ) -> FunctionTemplateInfoFlags {
        FunctionTemplateInfoFlags::new(<BitField<InstanceType, N, 12>>::update_u32_instance_type::<M, K>(
            self.value, value,
        ))
    }
}

impl BitFieldGroup<JSDisplayNamesFlags, u32> {
    #[inline]
    pub unsafe fn with_js_display_names_fallback(self, value: JSDisplayNamesFallback) -> JSDisplayNamesFlags {
        JSDisplayNamesFlags::new(BitFieldJSDisplayNamesFallback::update_js_display_names_fallback(self.value, value))
    }

    #[inline]
    pub unsafe fn with_language_display(self, value: LanguageDisplay) -> JSDisplayNamesFlags {
        JSDisplayNamesFlags::new(BitFieldLanguageDisplay::update_language_display(self.value, value))
    }
}

impl BitFieldGroup<JSDisposableStackBaseStatus, u32> {
    #[inline]
    pub unsafe fn with_disposable_stack_state(self, value: DisposableStackState) -> JSDisposableStackBaseStatus {
        JSDisposableStackBaseStatus::new(BitFieldDisposableStackState::update_disposable_stack_state(self.value, value))
    }
}

impl BitFieldGroup<DisplayFlags, u32> {
    #[inline]
    pub unsafe fn with_js_duration_format_display<const N: i32, const M: u32, const K: i32>(
        self,
        value: JSDurationFormatDisplay,
    ) -> DisplayFlags {
        DisplayFlags::new(<BitField<JSDurationFormatDisplay, N, 1>>::update_u32_js_duration_format_display::<M, K>(
            self.value, value,
        ))
    }
}

impl BitFieldGroup<StyleFlags, u32> {
    #[inline]
    pub unsafe fn with_field_style<const N: i32, const M: i32, const K: u32, const L: i32>(
        self,
        value: FieldStyle,
    ) -> StyleFlags {
        StyleFlags::new(<BitField<FieldStyle, N, M>>::update_u32_field_style::<K, L>(self.value, value))
    }
}

impl BitFieldGroup<JSPluralRulesFlags, u32> {
    #[inline]
    pub unsafe fn with_js_plural_rules_type(self, value: JSPluralRulesType) -> JSPluralRulesFlags {
        JSPluralRulesFlags::new(BitFieldJSPluralRulesType::update_js_plural_rules_type(self.value, value))
    }
}

impl BitFieldGroup<JSRelativeTimeFormatFlags, u32> {
    #[inline]
    pub unsafe fn with_js_relative_time_format_numeric(
        self,
        value: JSRelativeTimeFormatNumeric,
    ) -> JSRelativeTimeFormatFlags {
        JSRelativeTimeFormatFlags::new(BitFieldJSRelativeTimeFormatNumeric::update_js_relative_time_format_numeric(
            self.value, value,
        ))
    }
}

impl BitFieldGroup<ScriptFlags, u32> {
    #[inline]
    pub unsafe fn with_compilation_state(self, value: ScriptCompilationState) -> ScriptFlags {
        ScriptFlags::from_u32(BitFieldCompilationState::update_compilation_state(self.value, value))
    }
}
