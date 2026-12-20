// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/bit-field-group.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_promise::Promise_PromiseState;
use crate::src::base::bit_field::{
    BitField, BitField_CachedTieringDecision_4_3_u8, BitField_DisposableStackState_0_1, BitField_ElementsKind_2_6_u8,
    BitField_FastIterableState_0_2, BitField_PromiseState_0_2, BitField_bool_0_1, BitField_bool_12_1,
    BitField_bool_5_1, BitField_bool_9_1, BitField_i32_0_2, BitField_i32_10_11, BitField_i32_10_4, BitField_i32_2_28,
    BitField_i32_4_27, BitField_i32_5_4, BitField_u32_0_3_u8, BitField_u32_13_5, BitField_u32_1_30, BitField_u32_2_29,
    BitField_u32_5_26, BitField_u32_6_3, BitField_u8_3_5_u8, EscapeKindField, base_kShift_148a0, base_kShift_185f4,
    base_kShift_1b599, base_kShift_2d3a5, base_kShift_41d33, base_kShift_46c08, base_kShift_6949d, base_kShift_aba77,
    base_kShift_e82a8, base_kShift_f0bc7,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{CachedTieringDecision, ExtendedMapKind, LanguageMode, VariableAllocationInfo};
use crate::src::objects::api_callbacks::{AccessorInfo_Flags, InterceptorInfo_Flags};
use crate::src::objects::bytecode_array::BytecodeArray_CoverageFlags;
use crate::src::objects::call_site_info::CallSiteInfo_Flags;
use crate::src::objects::debug_objects::{DebugInfo_DebuggerHints, DebugInfo_Flags, StackFrameInfo_Flags};
use crate::src::objects::descriptor_array::{DescriptorArray_FastIterableState, DescriptorArray_Flags};
use crate::src::objects::dictionary::NameDictionary_Flags;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::{FeedbackVector_Flags, FeedbackVector_OsrState};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array_buffer::{JSArrayBufferView_Bits, JSArrayBuffer_Bits};
use crate::src::objects::js_date_time_format::JSDateTimeFormat_Flags;
use crate::src::objects::js_display_names::JSDisplayNames_Flags;
use crate::src::objects::js_disposable_stack::{DisposableStackState, JSDisposableStackBase_Status};
use crate::src::objects::js_duration_format::{
    JSDurationFormat_Display, JSDurationFormat_DisplayFlags, JSDurationFormat_StyleFlags,
};
use crate::src::objects::js_list_format::JSListFormat_Flags;
use crate::src::objects::js_plural_rules::{JSPluralRules_Flags, JSPluralRules_Type};
use crate::src::objects::js_promise::JSPromise_Flags;
use crate::src::objects::js_regexp::IrRegExpData_Bits;
use crate::src::objects::js_relative_time_format::{JSRelativeTimeFormat_Flags, JSRelativeTimeFormat_Numeric};
use crate::src::objects::js_segment_iterator::JSSegmentIterator_Flags;
use crate::src::objects::js_segmenter::{JSSegmenter_Flags, JSSegmenter_Granularity};
use crate::src::objects::js_segments::JSSegments_Flags;
use crate::src::objects::js_weak_refs::JSFinalizationRegistry_Flags;
use crate::src::objects::map::{ExtendedMap_BitsEx, Map_Bits1, Map_Bits2, Map_Bits3};
use crate::src::objects::name::{PrivateSymbolKind, Symbol_Flags};
use crate::src::objects::property_descriptor_object::PropertyDescriptorObject_Flags;
use crate::src::objects::property_details::PropertyAttributes;
use crate::src::objects::prototype_info::PrototypeInfo_Flags;
use crate::src::objects::scope_info::ScopeInfo_Flags;
use crate::src::objects::script::Script_Flags;
use crate::src::objects::shared_function_info::{SharedFunctionInfo_Flags, SharedFunctionInfo_Flags2};
use crate::src::objects::source_text_module::{ModuleRequest_Flags, SourceTextModule_Flags};
use crate::src::objects::templates::{FunctionTemplateInfo_Flags, ObjectTemplateInfo_Flags, TemplateInfo_Flags};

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
///     std::atomic<Bits1> bit_field_;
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
    pub value_: U,
    pub _of: std::marker::PhantomData<Derived>,
}

impl<Derived: Copy> BitFieldGroup<Derived, u32> {
    #[inline]
    pub unsafe fn internal_new_19a1f() -> Self { Self { value_: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn to_u32(self) -> u32 { self.value_ }

    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }

    #[inline]
    pub unsafe fn internal_get_const_64_fa84f<const N: i32, const M: u32>(self) -> bool {
        BitField::<bool, N, 1, u32>::base_decode_u32_37bc9::<M>(self.value_)
    }

    #[inline]
    pub unsafe fn internal_get_const_64_83e79<const N: i32, const M: i32, const K: u32, const L: i32>(self) -> i32 {
        BitField::<i32, N, M, u32>::base_decode_u32_94e85::<K, L>(self.value_)
    }

    #[inline]
    pub unsafe fn internal_get_const_64_3de9d<const N: i32, const M: i32, const K: u32, const L: i32>(self) -> u32 {
        BitField::<u32, N, M, u32>::base_decode_u32_f0a0f::<K, L>(self.value_)
    }

    #[inline]
    pub unsafe fn internal_get_const_64_83407<const N: i32, const M: i32, const K: u32, const L: i32>(self) -> u8 {
        BitField::<u8, N, M, u32>::base_decode_u32_b9b77::<K, L>(self.value_)
    }
}

impl<Derived: Copy> BitFieldGroup<Derived, u8> {
    #[inline]
    pub unsafe fn internal_new_d5d25() -> Self { Self { value_: 0, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn to_u8(self) -> u8 { self.value_ }

    #[inline]
    pub unsafe fn internal_get_const_64_a224f<const N: i32, const M: i32, const K: u8, const L: i32>(self) -> u8 {
        BitField::<u8, N, M, u8>::base_decode_u8_b04bb::<K, L>(self.value_)
    }

    #[inline]
    pub unsafe fn internal_get_const_64_cda1d<const N: i32, const M: u8>(self) -> bool {
        BitField::<bool, N, 1, u8>::base_decode_u8_9a98b::<M>(self.value_)
    }
}

impl BitFieldGroup<FeedbackVector_Flags, u16> {
    #[inline]
    pub unsafe fn internal_new_7607b() -> Self { Self { value_: 0, _of: std::marker::PhantomData } }
}

impl<Derived: Copy, U: Copy> BitFieldGroup<Derived, U> {
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn new_T(value: U) -> Self { Self { value_: value, _of: std::marker::PhantomData } }
}

impl BitFieldGroup<FeedbackVector_Flags, u16> {
    #[inline]
    pub unsafe fn internal_get_const_64_f2b3f<const N: i32, const M: u16>(self) -> bool {
        BitField::<bool, N, 1, u16>::base_decode_u16_f6653::<M>(self.value_)
    }

    #[inline]
    pub unsafe fn internal_with_bool_const_70_c5389<const N: i32, const M: u16, const K: i32>(
        self,
        value: bool,
    ) -> FeedbackVector_Flags {
        FeedbackVector_Flags::new_u16(BitField::<bool, N, 1, u16>::update_u16_bool::<M, K>(self.value_, value))
    }
}

impl BitFieldGroup<FeedbackVector_OsrState, u8> {
    #[inline]
    pub unsafe fn get_BitField_u32_0_3_u8(self) -> u32 {
        BitField_u32_0_3_u8::base_decode_u8_ce2d7::<{ BitField_u32_0_3_u8::base_kMask_94db8 }>(self.value_)
    }

    #[inline]
    pub unsafe fn with_BitField_u32_0_3_u8(self, value: u32) -> FeedbackVector_OsrState {
        FeedbackVector_OsrState::new_u8(BitField_u32_0_3_u8::update_u8_u32(self.value_, value))
    }
}

impl BitFieldGroup<FunctionTemplateInfo_Flags, u32> {
    #[inline]
    pub unsafe fn internal_get_const_64_97d37<const N: i32, const M: u32, const K: i32>(self) -> InstanceType {
        BitField::<InstanceType, N, 12, u32>::base_decode_u32_0ffa9::<M, K>(self.value_)
    }

    #[inline]
    pub unsafe fn internal_with_bool_const_70_3af1f<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> FunctionTemplateInfo_Flags {
        FunctionTemplateInfo_Flags::new(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_InstanceType<const N: i32, const M: u32, const K: i32>(
        self,
        value: InstanceType,
    ) -> FunctionTemplateInfo_Flags {
        FunctionTemplateInfo_Flags::new(BitField::<InstanceType, N, 12, u32>::update_u32_InstanceType::<M, K>(
            self.value_,
            value,
        ))
    }
}

impl BitFieldGroup<JSArrayBuffer_Bits, u32> {
    #[inline]
    pub unsafe fn internal_get_const_64_97a2b<T: Copy, const N: i32, const M: u32>(self) -> StrongAlias<T, bool> {
        BitField::<StrongAlias<T, bool>, N, 1, u32>::base_decode_u32_e93b5::<M>(self.value_)
    }

    #[inline]
    pub unsafe fn internal_with_bool_const_70_f6eef<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> JSArrayBuffer_Bits {
        JSArrayBuffer_Bits::new(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }

    #[inline]
    pub unsafe fn internal_with_T_const_70_cd5e3<T: Copy, const N: i32, const M: u32, const K: i32>(
        self,
        value: StrongAlias<T, bool>,
    ) -> JSArrayBuffer_Bits {
        JSArrayBuffer_Bits::new(BitField::<StrongAlias<T, bool>, N, 1, u32>::base_update_u32_T_21f09::<M, K>(
            self.value_,
            value,
        ))
    }
}

impl BitFieldGroup<SharedFunctionInfo_Flags2, u8> {
    #[inline]
    pub unsafe fn get_3f28(self) -> CachedTieringDecision {
        BitField_CachedTieringDecision_4_3_u8::base_decode_u8_e2b2f::<
            { BitField_CachedTieringDecision_4_3_u8::base_kMask_8c05f },
            { base_kShift_148a0 },
        >(self.value_)
    }

    #[inline]
    pub unsafe fn with_b4f0(self, value: CachedTieringDecision) -> SharedFunctionInfo_Flags2 {
        SharedFunctionInfo_Flags2::new_u8(BitField_CachedTieringDecision_4_3_u8::base_update_u8_T_053c3::<
            { BitField_CachedTieringDecision_4_3_u8::base_kMask_8c05f },
            { base_kShift_148a0 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<AccessorInfo_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_583ef<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> AccessorInfo_Flags {
        AccessorInfo_Flags::new_u32(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_SideEffectType<const N: i32, const M: u32, const K: i32>(
        self,
        value: SideEffectType,
    ) -> AccessorInfo_Flags {
        AccessorInfo_Flags::new_u32(BitField::<SideEffectType, N, 2, u32>::base_update_u32_T_5b0e5::<M, K>(
            self.value_,
            value,
        ))
    }

    #[inline]
    pub unsafe fn with_BitField_PropertyAttributes_6_3(self, value: PropertyAttributes) -> AccessorInfo_Flags {
        AccessorInfo_Flags::new_u32(BitField_u32_6_3::base_update_u32_T_9f03b::<
            { BitField_u32_6_3::base_kMask_31512 },
            { base_kShift_1b599 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<BytecodeArray_CoverageFlags, u32> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_76543<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> BytecodeArray_CoverageFlags {
        BytecodeArray_CoverageFlags::new_u32(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }
}

impl BitFieldGroup<CallSiteInfo_Flags, u32> {
    #[inline]
    pub unsafe fn with_BitField_bool_5_1(self, value: bool) -> CallSiteInfo_Flags {
        CallSiteInfo_Flags::new(BitField_bool_5_1::update_u32_bool::<
            { BitField_bool_5_1::base_kMask_1b288 },
            { base_kShift_aba77 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<DebugInfo_DebuggerHints, u32> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_47cf7<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> DebugInfo_DebuggerHints {
        DebugInfo_DebuggerHints::new(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }

    #[inline]
    pub unsafe fn internal_with_i32_const_70_ef1f9<
        const N: i32,
        const M: i32,
        const K: u32,
        const L: u32,
        const N2: i32,
    >(
        self,
        value: i32,
    ) -> DebugInfo_DebuggerHints {
        DebugInfo_DebuggerHints::new(BitField::<i32, N, M, u32>::update_u32_i32::<K, L, N2>(self.value_, value))
    }
}

impl BitFieldGroup<DebugInfo_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_0ffa7<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> DebugInfo_Flags {
        DebugInfo_Flags::new(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }
}

impl BitFieldGroup<DescriptorArray_Flags, u32> {
    #[inline]
    pub unsafe fn with_BitField_FastIterableState_0_2(
        self,
        value: DescriptorArray_FastIterableState,
    ) -> DescriptorArray_Flags {
        DescriptorArray_Flags::new_u32(BitField_FastIterableState_0_2::base_update_u32_T_a3d73::<
            { BitField_FastIterableState_0_2::base_kMask_1152d },
            { base_kShift_185f4 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<ExtendedMap_BitsEx, u8> {
    #[inline]
    pub unsafe fn with_BitField_u8_3_5_u8(self, value: u8) -> ExtendedMap_BitsEx {
        ExtendedMap_BitsEx::new_u8(BitField_u8_3_5_u8::update_u8(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_ExtendedMapKind_0_3_u8(self, value: ExtendedMapKind) -> ExtendedMap_BitsEx {
        ExtendedMap_BitsEx::new_u8(EscapeKindField::base_update_u8_T_a5e53::<
            { EscapeKindField::base_kMask_38102 },
            { base_kShift_185f4 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<FeedbackVector_OsrState, u8> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_4abb7<const N: i32, const M: u8, const K: i32>(
        self,
        value: bool,
    ) -> FeedbackVector_OsrState {
        FeedbackVector_OsrState::new_u8(BitField::<bool, N, 1, u8>::update_bool::<M, K>(self.value_, value))
    }
}

impl BitFieldGroup<InterceptorInfo_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_50523<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> InterceptorInfo_Flags {
        InterceptorInfo_Flags::new_u32(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }
}

impl BitFieldGroup<IrRegExpData_Bits, u32> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_a0e89<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> IrRegExpData_Bits {
        IrRegExpData_Bits::new_u32(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }
}

impl BitFieldGroup<JSArrayBufferView_Bits, u32> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_3a04f<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> JSArrayBufferView_Bits {
        JSArrayBufferView_Bits::new(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }
}

impl BitFieldGroup<JSDateTimeFormat_Flags, u32> {
    #[inline]
    pub unsafe fn with_BitField_bool_9_1(self, value: bool) -> JSDateTimeFormat_Flags {
        JSDateTimeFormat_Flags::new(BitField_bool_9_1::update_u32_bool::<
            { BitField_bool_9_1::base_kMask_fa0a0 },
            { base_kShift_2d3a5 },
        >(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_i32_10_11(self, value: i32) -> JSDateTimeFormat_Flags {
        JSDateTimeFormat_Flags::new(BitField_i32_10_11::update_u32_i32::<
            { BitField_i32_10_11::base_kMask_6b0aa },
            { BitField_i32_10_11::base_kMax_35ccf },
            { base_kShift_f0bc7 },
        >(self.value_, value))
    }

    #[inline]
    pub unsafe fn internal_with_T_const_70_086a7<const N: i32, const M: u32, const K: i32>(
        self,
        value: i32,
    ) -> JSDateTimeFormat_Flags {
        JSDateTimeFormat_Flags::new(BitField::<i32, N, 3, u32>::base_update_u32_T_5b0e5::<M, K>(self.value_, value))
    }
}

impl BitFieldGroup<JSDisplayNames_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_T_const_70_98db9<const N: i32, const M: i32, const K: u32, const L: i32>(
        self,
        value: i32,
    ) -> JSDisplayNames_Flags {
        JSDisplayNames_Flags::new(BitField::<i32, N, M, u32>::base_update_u32_T_5b0e5::<K, L>(self.value_, value))
    }
}

impl BitFieldGroup<JSDisposableStackBase_Status, u32> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_184b3<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> JSDisposableStackBase_Status {
        JSDisposableStackBase_Status::new(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_i32_4_27(self, value: i32) -> JSDisposableStackBase_Status {
        JSDisposableStackBase_Status::new(BitField_i32_4_27::update_u32_i32::<
            { BitField_i32_4_27::base_kMask_f6d81 },
            { BitField_i32_4_27::base_kMax_bb5a9 },
            { base_kShift_148a0 },
        >(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_182b(self, value: DisposableStackState) -> JSDisposableStackBase_Status {
        JSDisposableStackBase_Status::new(BitField_DisposableStackState_0_1::base_update_u32_T_5b0e5::<
            { BitField_DisposableStackState_0_1::base_kMask_4a742 },
            { base_kShift_185f4 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<JSDurationFormat_DisplayFlags, u32> {
    #[inline]
    pub unsafe fn with_BitField_i32_10_4(self, value: i32) -> JSDurationFormat_DisplayFlags {
        JSDurationFormat_DisplayFlags::new(BitField_i32_10_4::update_u32_i32::<
            { BitField_i32_10_4::base_kMask_c2640 },
            { BitField_i32_10_4::base_kMax_5f660 },
            { base_kShift_f0bc7 },
        >(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_Display<const N: i32, const M: u32, const K: i32>(
        self,
        value: JSDurationFormat_Display,
    ) -> JSDurationFormat_DisplayFlags {
        JSDurationFormat_DisplayFlags::new(BitField::<JSDurationFormat_Display, N, 1, u32>::base_update_u32_T_5b0e5::<
            M,
            K,
        >(self.value_, value))
    }
}

impl BitFieldGroup<JSDurationFormat_StyleFlags, u32> {
    #[inline]
    pub unsafe fn internal_with_T_const_70_b6c5f<const N: i32, const M: i32, const K: u32, const L: i32>(
        self,
        value: i32,
    ) -> JSDurationFormat_StyleFlags {
        JSDurationFormat_StyleFlags::new(BitField::<i32, N, M, u32>::base_update_u32_T_5b0e5::<K, L>(
            self.value_,
            value,
        ))
    }
}

impl BitFieldGroup<JSFinalizationRegistry_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_BitField_bool_0_1_bool_const_70_d5675(
        self,
        value: bool,
    ) -> JSFinalizationRegistry_Flags {
        JSFinalizationRegistry_Flags::new(BitField_bool_0_1::update_u32_bool::<
            { BitField_bool_0_1::base_kMask_7f9bd },
            { base_kShift_185f4 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<JSListFormat_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_T_const_70_2f49d<const N: i32, const M: u32, const K: i32>(
        self,
        value: i32,
    ) -> JSListFormat_Flags {
        JSListFormat_Flags::new(BitField::<i32, N, 2, u32>::base_update_u32_T_5b0e5::<M, K>(self.value_, value))
    }
}

impl BitFieldGroup<JSPluralRules_Flags, u32> {
    #[inline]
    pub unsafe fn with_BitField_Type_0_1(self, value: JSPluralRules_Type) -> JSPluralRules_Flags {
        JSPluralRules_Flags::new(BitField_DisposableStackState_0_1::base_update_u32_T_5b0e5::<
            { BitField_DisposableStackState_0_1::base_kMask_e6112 },
            { base_kShift_185f4 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<JSPromise_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_1409d<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> JSPromise_Flags {
        JSPromise_Flags::new_u32(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_u32_5_26(self, value: u32) -> JSPromise_Flags {
        JSPromise_Flags::new_u32(BitField_u32_5_26::update_u32_u32::<
            { BitField_u32_5_26::base_kMask_1f547 },
            { BitField_u32_5_26::base_kMax_25d48 },
            { base_kShift_aba77 },
        >(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_PromiseState_0_2(self, value: Promise_PromiseState) -> JSPromise_Flags {
        JSPromise_Flags::new_u32(BitField_PromiseState_0_2::base_update_u32_T_9f03b::<
            { BitField_PromiseState_0_2::base_kMask_0f890 },
            { base_kShift_185f4 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<JSRelativeTimeFormat_Flags, u32> {
    #[inline]
    pub unsafe fn with_BitField_Numeric_0_1(self, value: JSRelativeTimeFormat_Numeric) -> JSRelativeTimeFormat_Flags {
        JSRelativeTimeFormat_Flags::new(BitField_DisposableStackState_0_1::base_update_u32_T_5b0e5::<
            { BitField_DisposableStackState_0_1::base_kMask_f47a7 },
            { base_kShift_185f4 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<JSSegmentIterator_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_BitField_Granularity_0_2_Granularity_const_70_cf706(
        self,
        value: JSSegmenter_Granularity,
    ) -> JSSegmentIterator_Flags {
        JSSegmentIterator_Flags::new(BitField_i32_0_2::base_update_u32_T_5b0e5::<
            { BitField_i32_0_2::base_kMask_1488b },
            { base_kShift_185f4 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<JSSegmenter_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_BitField_Granularity_0_2_Granularity_const_70_3255c(
        self,
        value: JSSegmenter_Granularity,
    ) -> JSSegmenter_Flags {
        JSSegmenter_Flags::new(BitField_i32_0_2::base_update_u32_T_5b0e5::<
            { BitField_i32_0_2::base_kMask_1488b },
            { base_kShift_185f4 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<JSSegments_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_BitField_Granularity_0_2_Granularity_const_70_6c3ff(
        self,
        value: JSSegmenter_Granularity,
    ) -> JSSegments_Flags {
        JSSegments_Flags::new(BitField_i32_0_2::base_update_u32_T_5b0e5::<
            { BitField_i32_0_2::base_kMask_1488b },
            { base_kShift_185f4 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<Map_Bits1, u8> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_79957<const N: i32, const M: u8, const K: i32>(
        self,
        value: bool,
    ) -> Map_Bits1 {
        Map_Bits1::new(BitField::<bool, N, 1, u8>::update_bool::<M, K>(self.value_, value))
    }
}

impl BitFieldGroup<Map_Bits2, u8> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_34e11<const N: i32, const M: u8, const K: i32>(
        self,
        value: bool,
    ) -> Map_Bits2 {
        Map_Bits2::new_u8(BitField::<bool, N, 1, u8>::update_bool::<M, K>(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_ElementsKind_2_6_u8(self, value: ElementsKind) -> Map_Bits2 {
        Map_Bits2::new_u8(BitField_ElementsKind_2_6_u8::base_update_u8_T_a5e53::<
            { BitField_ElementsKind_2_6_u8::base_kMask_02778 },
            { base_kShift_e82a8 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<Map_Bits3, u32> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_e36f9<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> Map_Bits3 {
        Map_Bits3::new_u32(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }

    #[inline]
    pub unsafe fn internal_with_i32_const_70_21abf<
        const N: i32,
        const M: i32,
        const K: u32,
        const L: u32,
        const N2: i32,
    >(
        self,
        value: i32,
    ) -> Map_Bits3 {
        Map_Bits3::new_u32(BitField::<i32, N, M, u32>::update_u32_i32::<K, L, N2>(self.value_, value))
    }
}

impl BitFieldGroup<ModuleRequest_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_BitField_u32_2_29_u32_const_70_c80c3(self, value: u32) -> ModuleRequest_Flags {
        ModuleRequest_Flags::new_u32(BitField_u32_2_29::update_u32_u32::<
            { BitField_u32_2_29::base_kMask_80ef9 },
            { BitField_u32_2_29::base_kMax_ff26d },
            { base_kShift_e82a8 },
        >(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_ModuleImportPhase_0_2(self, value: ModuleImportPhase) -> ModuleRequest_Flags {
        ModuleRequest_Flags::new_u32(BitField_i32_0_2::base_update_u32_T_5b0e5::<
            { BitField_i32_0_2::base_kMask_ecef5 },
            { base_kShift_185f4 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<NameDictionary_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_BitField_bool_0_1_bool_const_70_8f23c(self, value: bool) -> NameDictionary_Flags {
        NameDictionary_Flags::new(BitField_bool_0_1::update_u32_bool::<
            { BitField_bool_0_1::base_kMask_7f9bd },
            { base_kShift_185f4 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<ObjectTemplateInfo_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_9d2a9<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> ObjectTemplateInfo_Flags {
        ObjectTemplateInfo_Flags::new(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_i32_2_28(self, value: i32) -> ObjectTemplateInfo_Flags {
        ObjectTemplateInfo_Flags::new(BitField_i32_2_28::update_u32_i32::<
            { BitField_i32_2_28::base_kMask_bce87 },
            { BitField_i32_2_28::base_kMax_fbd7a },
            { base_kShift_e82a8 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<PropertyDescriptorObject_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_86ff1<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> PropertyDescriptorObject_Flags {
        PropertyDescriptorObject_Flags::new_u32(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(
            self.value_,
            value,
        ))
    }
}

impl BitFieldGroup<PrototypeInfo_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_BitField_bool_0_1_bool_const_70_29dce(self, value: bool) -> PrototypeInfo_Flags {
        PrototypeInfo_Flags::new_u32(BitField_bool_0_1::update_u32_bool::<
            { BitField_bool_0_1::base_kMask_7f9bd },
            { base_kShift_185f4 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<ScopeInfo_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_39a2f<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }

    #[inline]
    pub unsafe fn internal_with_T_const_70_0bda7<const N: i32, const M: i32, const K: u32, const L: i32>(
        self,
        value: u8,
    ) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField::<u8, N, M, u32>::base_update_u32_T_a3d73::<K, L>(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_VariableAllocationInfo<const N: i32, const M: u32, const K: i32>(
        self,
        value: VariableAllocationInfo,
    ) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField::<VariableAllocationInfo, N, 2, u32>::base_update_u32_T_5b0e5::<M, K>(
            self.value_,
            value,
        ))
    }

    #[inline]
    pub unsafe fn with_BitField_LanguageMode_5_1(self, value: LanguageMode) -> ScopeInfo_Flags {
        ScopeInfo_Flags::new_u32(BitField_bool_5_1::update_u32_LanguageMode::<
            { BitField_bool_5_1::base_kMask_85302 },
            { base_kShift_aba77 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<Script_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_25b8f<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> Script_Flags {
        Script_Flags::new_u32(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }

    #[inline]
    pub unsafe fn internal_with_T_const_70_52f83<const N: i32, const M: i32, const K: u32, const L: i32>(
        self,
        value: i32,
    ) -> Script_Flags {
        Script_Flags::new_u32(BitField::<i32, N, M, u32>::base_update_u32_T_5b0e5::<K, L>(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_i32_5_4(self, value: i32) -> Script_Flags {
        Script_Flags::new_u32(BitField_i32_5_4::update_u32_i32::<
            { BitField_i32_5_4::base_kMask_276eb },
            { BitField_i32_5_4::base_kMax_6fa8b },
            { base_kShift_aba77 },
        >(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_LanguageMode_12_1(self, value: LanguageMode) -> Script_Flags {
        Script_Flags::new_u32(BitField_bool_12_1::update_u32_LanguageMode::<
            { BitField_bool_12_1::base_kMask_57f1c },
            { base_kShift_46c08 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<SharedFunctionInfo_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_691bb<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }

    #[inline]
    pub unsafe fn internal_with_T_const_70_87755<const N: i32, const M: i32, const K: u32, const L: i32>(
        self,
        value: u8,
    ) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField::<u8, N, M, u32>::base_update_u32_T_a3d73::<K, L>(
            self.value_,
            value,
        ))
    }

    #[inline]
    pub unsafe fn with_BitField_u32_13_5(self, value: u32) -> SharedFunctionInfo_Flags {
        SharedFunctionInfo_Flags::new_u32(BitField_u32_13_5::update_u32_u32::<
            { BitField_u32_13_5::base_kMask_c0205 },
            { BitField_u32_13_5::base_kMax_a7d6e },
            { base_kShift_6949d },
        >(self.value_, value))
    }
}

impl BitFieldGroup<SharedFunctionInfo_Flags2, u8> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_ce303<const N: i32, const M: u8, const K: i32>(
        self,
        value: bool,
    ) -> SharedFunctionInfo_Flags2 {
        SharedFunctionInfo_Flags2::new_u8(BitField::<bool, N, 1, u8>::update_bool::<M, K>(self.value_, value))
    }
}

impl BitFieldGroup<SourceTextModule_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_BitField_bool_0_1_bool_const_70_3d21e(self, value: bool) -> SourceTextModule_Flags {
        SourceTextModule_Flags::new(BitField_bool_0_1::update_u32_bool::<
            { BitField_bool_0_1::base_kMask_7f9bd },
            { base_kShift_185f4 },
        >(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_u32_1_30(self, value: u32) -> SourceTextModule_Flags {
        SourceTextModule_Flags::new(BitField_u32_1_30::update_u32_u32::<
            { BitField_u32_1_30::base_kMask_b2043 },
            { BitField_u32_1_30::base_kMax_04e7e },
            { base_kShift_41d33 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<StackFrameInfo_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_BitField_bool_0_1_bool_const_70_f816a(self, value: bool) -> StackFrameInfo_Flags {
        StackFrameInfo_Flags::new_u32(BitField_bool_0_1::update_u32_bool::<
            { BitField_bool_0_1::base_kMask_7f9bd },
            { base_kShift_185f4 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<Symbol_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_2a735<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> Symbol_Flags {
        Symbol_Flags::new(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }

    #[inline]
    pub unsafe fn with_BitField_PrivateSymbolKind_0_2(self, value: PrivateSymbolKind) -> Symbol_Flags {
        Symbol_Flags::new(BitField_FastIterableState_0_2::base_update_u32_T_a3d73::<
            { BitField_FastIterableState_0_2::base_kMask_c29f6 },
            { base_kShift_185f4 },
        >(self.value_, value))
    }
}

impl BitFieldGroup<TemplateInfo_Flags, u32> {
    #[inline]
    pub unsafe fn internal_with_bool_const_70_137c3<const N: i32, const M: u32, const K: i32>(
        self,
        value: bool,
    ) -> TemplateInfo_Flags {
        TemplateInfo_Flags::new(BitField::<bool, N, 1, u32>::update_u32_bool::<M, K>(self.value_, value))
    }

    #[inline]
    pub unsafe fn internal_with_BitField_u32_2_29_u32_const_70_80b6c(self, value: u32) -> TemplateInfo_Flags {
        TemplateInfo_Flags::new(BitField_u32_2_29::update_u32_u32::<
            { BitField_u32_2_29::base_kMask_80ef9 },
            { BitField_u32_2_29::base_kMax_ff26d },
            { base_kShift_e82a8 },
        >(self.value_, value))
    }
}
