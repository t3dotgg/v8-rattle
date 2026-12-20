// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/keyed-store-generic.cc, src/ic/keyed-store-generic.h

use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::source_location::source_location;
use crate::src::builtins::copies::include::v8_maybe::{Just_LanguageMode, Maybe_LanguageMode, Nothing_LanguageMode};
use crate::src::builtins::copies::lib::__optional::optional::{
    optional_TNode_HeapObject, optional_TNode_IntPtrT, optional_TNode_Smi, optional_TNode_Uint32T,
    optional_TNode_UintPtrT,
};
use crate::src::builtins::copies::lib::initializer_list::initializer_list_CodeAssemblerVariable_ptr;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_005a1, __Cr_source_location___impl_value_04a8b,
    __Cr_source_location___impl_value_07474, __Cr_source_location___impl_value_13482,
    __Cr_source_location___impl_value_13aca, __Cr_source_location___impl_value_1480c,
    __Cr_source_location___impl_value_17293, __Cr_source_location___impl_value_29b2d,
    __Cr_source_location___impl_value_2eabd, __Cr_source_location___impl_value_35830,
    __Cr_source_location___impl_value_39759, __Cr_source_location___impl_value_3e6cf,
    __Cr_source_location___impl_value_447b3, __Cr_source_location___impl_value_4f79e,
    __Cr_source_location___impl_value_50e7d, __Cr_source_location___impl_value_5dc89,
    __Cr_source_location___impl_value_64988, __Cr_source_location___impl_value_6644a,
    __Cr_source_location___impl_value_67fcb, __Cr_source_location___impl_value_81f5a,
    __Cr_source_location___impl_value_8470f, __Cr_source_location___impl_value_8d9dd,
    __Cr_source_location___impl_value_8e505, __Cr_source_location___impl_value_a2866,
    __Cr_source_location___impl_value_a3443, __Cr_source_location___impl_value_a67e3,
    __Cr_source_location___impl_value_b694d, __Cr_source_location___impl_value_bc3bb,
    __Cr_source_location___impl_value_bf23f, __Cr_source_location___impl_value_c0281,
    __Cr_source_location___impl_value_c7772, __Cr_source_location___impl_value_d2bdb,
    __Cr_source_location___impl_value_d7abe, __Cr_source_location___impl_value_dcbe2,
    __Cr_source_location___impl_value_eda6d, __Cr_source_location___impl_value_eee19,
    __Cr_source_location___impl_value_f2c39, __Cr_source_location___impl_value_f6b28,
    __Cr_source_location___impl_value_f810a,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_JSAnyNotSmi, TNode_JSReceiver, TNode_Name, TNode_NativeContext,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_HeapObject_1, CodeAssembler_CheckedNode_JSAnyNotSmi_1, CodeAssembler_CheckedNode_JSAny_1,
    CodeAssembler_CheckedNode_JSObject_1, CodeAssembler_CheckedNode_Name_1, CodeAssembler_CheckedNode_Object_1,
    TypedCodeAssemblerVariable_HeapObject, TypedCodeAssemblerVariable_IntPtrT, TypedCodeAssemblerVariable_Map,
    TypedCodeAssemblerVariable_MaybeObject, TypedCodeAssemblerVariable_Name,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::interface_descriptors::{StoreNoFeedbackDescriptor, StoreWithVectorDescriptor};
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::codegen::tnode::{
    TNode_0ae0, TNode_BoolT, TNode_Context, TNode_FixedArrayBase, TNode_HeapObject, TNode_Int32T, TNode_IntPtrT,
    TNode_IntegralT, TNode_JSAny, TNode_JSObject, TNode_Map, TNode_MaybeObject, TNode_Object, TNode_TaggedIndex,
    TNode_Uint16T, TNode_Word32T, TNode_WordT,
};
use crate::src::common::globals::{
    LanguageMode, branch_hint, define_keyed_own_property_in_literal_flag, goto_hint, kInt32Size, kTaggedSize,
    kUndefinedNanInt64, kUndefinedNanLower32, language_mode,
};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, CodeAssembler_CheckedNode_Object_0,
    CodeAssembler_MessageWithSourceLocation, TypedCodeAssemblerVariable_Object,
};
use crate::src::copies::lib::__functional::function::__Cr_function_fn_b4b16;
use crate::src::copies::lib::__optional::optional::optional_TNode_Object;
use crate::src::flags::flags::FlagValues;
use crate::src::ic::accessor_assembler::{
    AccessorAssembler, AccessorAssembler_StoreICParameters, AccessorAssembler_StoreTransitionMapFlags, ExitPoint,
    accessor_assembler_ic_mode, accessor_assembler_store_ic_mode,
};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::{
    DICTIONARY_ELEMENTS, ElementsKind, FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND, GetHoleyElementsKind,
    HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, HOLEY_SMI_ELEMENTS, NO_ELEMENTS, PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS,
    PACKED_SMI_ELEMENTS,
};
use crate::src::objects::fixed_array::WeakFixedArray;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::map::Map;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::transitions::TransitionArray;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::utils::utils::FeedbackSlot;
use std::mem::offset_of;

pub type StoreMode = i32;
pub mod store_mode {
    pub const kSet: i32 = 0;
    pub const kDefineKeyedOwnInLiteral: i32 = 1;
    pub const kDefineNamedOwn: i32 = 2;
    pub const kDefineKeyedOwn: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreGenericAssembler {
    pub base: AccessorAssembler,
    pub mode_: StoreMode,
}

impl rt::Destroy for KeyedStoreGenericAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedStoreGenericAssembler) { KeyedStoreGenericAssembler::dtor(this) }
}

impl KeyedStoreGenericAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AccessorAssembler::dtor(this as *mut AccessorAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState, mode: StoreMode) {
        AccessorAssembler::ctor(this as *mut AccessorAssembler, state);
        (*this).mode_ = mode;
    }
}

pub type KeyedStoreGenericAssembler_UpdateLength = u32;
impl KeyedStoreGenericAssembler {
    pub const kDontChangeLength: KeyedStoreGenericAssembler_UpdateLength = 0;
    pub const kIncrementLengthByOne: KeyedStoreGenericAssembler_UpdateLength = 1;
    pub const kBumpLengthWithGap: KeyedStoreGenericAssembler_UpdateLength = 2;
}

pub type KeyedStoreGenericAssembler_UseStubCache = u32;
impl KeyedStoreGenericAssembler {
    pub const kUseStubCache: KeyedStoreGenericAssembler_UseStubCache = 0;
    pub const kDontUseStubCache: KeyedStoreGenericAssembler_UseStubCache = 1;

    #[inline]
    pub unsafe fn EmitGenericPropertyStore(
        this: *mut Self,
        receiver: TNode_JSReceiver,
        receiver_map: TNode_Map,
        instance_type: TNode_Uint16T,
        p: *const AccessorAssembler_StoreICParameters,
        slow: *mut CodeAssemblerLabel,
    ) {
        let mut direct_exit = ExitPoint::new(&raw mut (*this).base.base);
        let _direct_exit = rt::guard(&raw mut direct_exit);
        Self::EmitGenericPropertyStore_ExitPoint_ptr(
            this,
            receiver,
            receiver_map,
            instance_type,
            p,
            &raw mut direct_exit,
            slow,
            Nothing_LanguageMode(),
            Self::kDontUseStubCache,
        );
    }

    #[inline]
    pub unsafe fn IsSet(this: *const Self) -> bool { (*this).mode_ == store_mode::kSet }

    #[inline]
    pub unsafe fn IsDefineKeyedOwnInLiteral(this: *const Self) -> bool {
        (*this).mode_ == store_mode::kDefineKeyedOwnInLiteral
    }

    #[inline]
    pub unsafe fn IsDefineNamedOwn(this: *const Self) -> bool { (*this).mode_ == store_mode::kDefineNamedOwn }

    #[inline]
    pub unsafe fn IsDefineKeyedOwn(this: *const Self) -> bool { (*this).mode_ == store_mode::kDefineKeyedOwn }

    #[inline]
    pub unsafe fn IsAnyDefineOwn(this: *const Self) -> bool {
        Self::IsDefineNamedOwn(this) || Self::IsDefineKeyedOwn(this)
    }

    #[inline]
    pub unsafe fn ShouldCheckPrototype(this: *const Self) -> bool { Self::IsSet(this) }

    #[inline]
    pub unsafe fn ShouldReconfigureExisting(this: *const Self) -> bool { Self::IsDefineKeyedOwnInLiteral(this) }

    #[inline]
    pub unsafe fn ShouldCallSetter(this: *const Self) -> bool { Self::IsSet(this) }

    #[inline]
    pub unsafe fn ShouldCheckPrototypeValidity(this: *const Self) -> bool { Self::IsSet(this) }
}

impl KeyedStoreMegamorphicGenerator {
    // static
    pub unsafe fn Generate(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(KeyedStoreGenericAssembler);
        KeyedStoreGenericAssembler::ctor(&raw mut assembler, state, store_mode::kSet);
        let _assembler = rt::guard(&raw mut assembler);
        KeyedStoreGenericAssembler::KeyedStoreMegamorphic(&raw mut assembler);
    }
}

impl KeyedStoreGenericGenerator {
    // static
    pub unsafe fn Generate(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(KeyedStoreGenericAssembler);
        KeyedStoreGenericAssembler::ctor(&raw mut assembler, state, store_mode::kSet);
        let _assembler = rt::guard(&raw mut assembler);
        KeyedStoreGenericAssembler::KeyedStoreGeneric(&raw mut assembler);
    }
}

impl DefineKeyedOwnGenericGenerator {
    // static
    pub unsafe fn Generate(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(KeyedStoreGenericAssembler);
        KeyedStoreGenericAssembler::ctor(&raw mut assembler, state, store_mode::kDefineKeyedOwn);
        let _assembler = rt::guard(&raw mut assembler);
        KeyedStoreGenericAssembler::KeyedStoreGeneric(&raw mut assembler);
    }
}

impl StoreICNoFeedbackGenerator {
    // static
    pub unsafe fn Generate(state: *mut CodeAssemblerState) {
        let mut assembler = rt::room!(KeyedStoreGenericAssembler);
        KeyedStoreGenericAssembler::ctor(&raw mut assembler, state, store_mode::kSet);
        let _assembler = rt::guard(&raw mut assembler);
        KeyedStoreGenericAssembler::StoreIC_NoFeedback(&raw mut assembler);
    }
}

impl DefineNamedOwnICNoFeedbackGenerator {
    // static
    pub unsafe fn Generate(state: *mut CodeAssemblerState) {
        // TODO(v8:12548): it's a hack to reuse KeyedStoreGenericAssembler for
        // DefineNamedOwnIC, we should separate it out.
        let mut assembler = rt::room!(KeyedStoreGenericAssembler);
        KeyedStoreGenericAssembler::ctor(&raw mut assembler, state, store_mode::kDefineNamedOwn);
        let _assembler = rt::guard(&raw mut assembler);
        KeyedStoreGenericAssembler::StoreIC_NoFeedback(&raw mut assembler);
    }
}

impl KeyedStoreGenericGenerator {
    // static
    pub unsafe fn SetProperty_TNode_JSReceiver(
        state: *mut CodeAssemblerState,
        context: TNode_Context,
        receiver: TNode_JSReceiver,
        is_simple_receiver: TNode_BoolT,
        name: TNode_Name,
        value: TNode_Object,
        language_mode: LanguageMode,
    ) {
        let mut assembler = rt::room!(KeyedStoreGenericAssembler);
        KeyedStoreGenericAssembler::ctor(&raw mut assembler, state, store_mode::kSet);
        let _assembler = rt::guard(&raw mut assembler);
        KeyedStoreGenericAssembler::StoreProperty_TNode_JSReceiver(
            &raw mut assembler,
            context,
            receiver,
            is_simple_receiver,
            name,
            value,
            language_mode,
        );
    }

    // static
    pub unsafe fn SetProperty(
        state: *mut CodeAssemblerState,
        context: TNode_Context,
        receiver: TNode_JSAny,
        key: TNode_Object,
        value: TNode_Object,
        language_mode: LanguageMode,
    ) {
        let mut assembler = rt::room!(KeyedStoreGenericAssembler);
        KeyedStoreGenericAssembler::ctor(&raw mut assembler, state, store_mode::kSet);
        let _assembler = rt::guard(&raw mut assembler);
        KeyedStoreGenericAssembler::StoreProperty(&raw mut assembler, context, receiver, key, value, language_mode);
    }

    // static
    pub unsafe fn CreateDataProperty(
        state: *mut CodeAssemblerState,
        context: TNode_Context,
        receiver: TNode_JSObject,
        key: TNode_Object,
        value: TNode_Object,
    ) {
        let mut assembler = rt::room!(KeyedStoreGenericAssembler);
        KeyedStoreGenericAssembler::ctor(&raw mut assembler, state, store_mode::kDefineKeyedOwnInLiteral);
        let _assembler = rt::guard(&raw mut assembler);
        KeyedStoreGenericAssembler::StoreProperty(
            &raw mut assembler,
            context,
            TNode_JSAny::new_JSObject(receiver),
            key,
            value,
            language_mode::kStrict,
        );
    }
}

impl KeyedStoreGenericAssembler {
    pub unsafe fn BranchIfPrototypesMayHaveReadOnlyElements(
        this: *mut Self,
        receiver_map: TNode_Map,
        maybe_read_only_elements: *mut CodeAssemblerLabel,
        only_fast_writable_elements: *mut CodeAssemblerLabel,
    ) {
        let mut var_map = rt::room!(TypedCodeAssemblerVariable_Map);
        TypedCodeAssemblerVariable_Map::ctor(&raw mut var_map, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_map = rt::guard(&raw mut var_map);
        TypedCodeAssemblerVariable_Map::op_assign(&raw mut var_map, receiver_map);
        let mut loop_body = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut loop_body,
            &raw mut (*this).base.base.base_CodeAssembler,
            &raw mut var_map as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop_body = rt::guard(&raw mut loop_body);
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut loop_body);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut loop_body);
        let map = TypedCodeAssemblerVariable_Map::value(&raw const var_map);
        let prototype =
            TNode_HeapObject::new_JSPrototype(CodeStubAssembler::LoadMapPrototype(&raw mut (*this).base.base, map));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNull(
                &raw mut (*this).base.base,
                TNode_Object::new_HeapObject(prototype),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1480c.p() }),
            )),
            only_fast_writable_elements,
            goto_hint::kNone,
        );
        let prototype_map = CodeStubAssembler::LoadMap(&raw mut (*this).base.base, prototype);
        TypedCodeAssemblerVariable_Map::op_assign(&raw mut var_map, prototype_map);
        let instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, prototype_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCustomElementsReceiverInstanceType(
                &raw mut (*this).base.base,
                TNode_Int32T::new_Uint16T(instance_type),
            )),
            maybe_read_only_elements,
            goto_hint::kNone,
        );
        let elements_kind = CodeStubAssembler::LoadMapElementsKind(&raw mut (*this).base.base, prototype_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsFastOrNonExtensibleOrSealedElementsKind(
                &raw mut (*this).base.base,
                elements_kind,
            )),
            &raw mut loop_body,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    NO_ELEMENTS as i32,
                )),
            )),
            &raw mut loop_body,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, maybe_read_only_elements);
    }

    pub unsafe fn TryRewriteElements(
        this: *mut Self,
        receiver: TNode_JSObject,
        receiver_map: TNode_Map,
        elements: TNode_FixedArrayBase,
        native_context: TNode_NativeContext,
        from_kind: ElementsKind,
        to_kind: ElementsKind,
        bailout: *mut CodeAssemblerLabel,
    ) {
        let holey_from_kind = GetHoleyElementsKind(from_kind);
        let holey_to_kind = GetHoleyElementsKind(to_kind);
        if AllocationSite::ShouldTrack_ElementsKind(from_kind, to_kind) {
            CodeStubAssembler::TrapAllocationSiteInCache(&raw mut (*this).base.base, receiver, bailout);
        }
        let mut perform_transition = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut perform_transition,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _perform_transition = rt::guard(&raw mut perform_transition);
        let mut check_holey_map = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut check_holey_map,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _check_holey_map = rt::guard(&raw mut check_holey_map);
        let mut var_target_map = rt::room!(TypedCodeAssemblerVariable_Map);
        TypedCodeAssemblerVariable_Map::ctor(&raw mut var_target_map, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_target_map = rt::guard(&raw mut var_target_map);
        // Check if the receiver has the default |from_kind| map.
        let packed_map =
            CodeStubAssembler::LoadJSArrayElementsMap(&raw mut (*this).base.base, from_kind, native_context);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedNotEqual(
                &raw mut (*this).base.base,
                TNode_0ae0::new_Map(receiver_map),
                TNode_0ae0::new_Map(packed_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_07474.p() }),
            )),
            &raw mut check_holey_map,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_Map::op_assign(
            &raw mut var_target_map,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::ArrayMapIndex(to_kind),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut perform_transition);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut check_holey_map);
        let holey_map = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode_Context::new_NativeContext(native_context),
            Context::ArrayMapIndex(holey_from_kind),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedNotEqual(
                &raw mut (*this).base.base,
                TNode_0ae0::new_Map(receiver_map),
                TNode_0ae0::new_Object(holey_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_64988.p() }),
            )),
            bailout,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable_Map::op_assign(
            &raw mut var_target_map,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode_Context::new_NativeContext(native_context),
                    Context::ArrayMapIndex(holey_to_kind),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut perform_transition);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut perform_transition);
        if CodeStubAssembler::IsDoubleElementsKind(&raw mut (*this).base.base, from_kind)
            != CodeStubAssembler::IsDoubleElementsKind(&raw mut (*this).base.base, to_kind)
        {
            let capacity = CodeStubAssembler::LoadFixedArrayBaseLength(&raw mut (*this).base.base, elements);
            CodeStubAssembler::GrowElementsCapacity_IntPtrT(
                &raw mut (*this).base.base,
                TNode_HeapObject::new_JSObject(receiver),
                elements,
                from_kind,
                to_kind,
                capacity,
                capacity,
                bailout,
            );
        }
        CodeStubAssembler::StoreMap(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_JSObject(receiver),
            TypedCodeAssemblerVariable_Map::value(&raw const var_target_map),
        );
    }

    pub unsafe fn TryChangeToHoleyMapHelper(
        this: *mut Self,
        receiver: TNode_JSObject,
        receiver_map: TNode_Map,
        native_context: TNode_NativeContext,
        packed_kind: ElementsKind,
        holey_kind: ElementsKind,
        done: *mut CodeAssemblerLabel,
        map_mismatch: *mut CodeAssemblerLabel,
        bailout: *mut CodeAssemblerLabel,
    ) {
        let packed_map =
            CodeStubAssembler::LoadJSArrayElementsMap(&raw mut (*this).base.base, packed_kind, native_context);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedNotEqual(
                &raw mut (*this).base.base,
                TNode_0ae0::new_Map(receiver_map),
                TNode_0ae0::new_Map(packed_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_04a8b.p() }),
            )),
            map_mismatch,
            goto_hint::kNone,
        );
        if AllocationSite::ShouldTrack_ElementsKind(packed_kind, holey_kind) {
            CodeStubAssembler::TrapAllocationSiteInCache(&raw mut (*this).base.base, receiver, bailout);
        }
        let holey_map = CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode_Context::new_NativeContext(native_context),
                Context::ArrayMapIndex(holey_kind),
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeStubAssembler::StoreMap(&raw mut (*this).base.base, TNode_HeapObject::new_JSObject(receiver), holey_map);
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
    }

    pub unsafe fn TryChangeToHoleyMap(
        this: *mut Self,
        receiver: TNode_JSObject,
        receiver_map: TNode_Map,
        current_elements_kind: TNode_Word32T,
        context: TNode_Context,
        packed_kind: ElementsKind,
        bailout: *mut CodeAssemblerLabel,
    ) {
        let holey_kind = GetHoleyElementsKind(packed_kind);
        let mut already_holey = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut already_holey,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _already_holey = rt::guard(&raw mut already_holey);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                current_elements_kind,
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    holey_kind as i32,
                )),
            )),
            &raw mut already_holey,
            goto_hint::kNone,
        );
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        Self::TryChangeToHoleyMapHelper(
            this,
            receiver,
            receiver_map,
            native_context,
            packed_kind,
            holey_kind,
            &raw mut already_holey,
            bailout,
            bailout,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut already_holey);
    }

    pub unsafe fn TryChangeToHoleyMapMulti(
        this: *mut Self,
        receiver: TNode_JSObject,
        receiver_map: TNode_Map,
        current_elements_kind: TNode_Word32T,
        context: TNode_Context,
        packed_kind: ElementsKind,
        packed_kind_2: ElementsKind,
        bailout: *mut CodeAssemblerLabel,
    ) {
        let holey_kind = GetHoleyElementsKind(packed_kind);
        let holey_kind_2 = GetHoleyElementsKind(packed_kind_2);
        let mut already_holey = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut already_holey,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _already_holey = rt::guard(&raw mut already_holey);
        let mut check_other_kind = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut check_other_kind,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _check_other_kind = rt::guard(&raw mut check_other_kind);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                current_elements_kind,
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    holey_kind as i32,
                )),
            )),
            &raw mut already_holey,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                current_elements_kind,
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    holey_kind_2 as i32,
                )),
            )),
            &raw mut already_holey,
            goto_hint::kNone,
        );
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        Self::TryChangeToHoleyMapHelper(
            this,
            receiver,
            receiver_map,
            native_context,
            packed_kind,
            holey_kind,
            &raw mut already_holey,
            &raw mut check_other_kind,
            bailout,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut check_other_kind);
        Self::TryChangeToHoleyMapHelper(
            this,
            receiver,
            receiver_map,
            native_context,
            packed_kind_2,
            holey_kind_2,
            &raw mut already_holey,
            bailout,
            bailout,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut already_holey);
    }

    pub unsafe fn MaybeUpdateLengthAndReturn(
        this: *mut Self,
        receiver: TNode_JSObject,
        index: TNode_IntPtrT,
        value: TNode_Object,
        update_length: KeyedStoreGenericAssembler_UpdateLength,
    ) {
        if update_length as i32 != Self::kDontChangeLength as i32 {
            let new_length = CodeStubAssembler::SmiTag(
                &raw mut (*this).base.base,
                CodeAssembler::Signed(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_WordT::new_IntPtrT(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        index,
                        CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
                    )),
                ),
            );
            CodeStubAssembler::StoreObjectFieldNoWriteBarrier_Smi(
                &raw mut (*this).base.base,
                TNode_HeapObject::new_JSObject(receiver),
                offset_of!(JSArray, length_) as i32,
                new_length,
            );
        }
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, value);
    }

    pub unsafe fn StoreElementWithCapacity(
        this: *mut Self,
        receiver: TNode_JSObject,
        receiver_map: TNode_Map,
        elements: TNode_FixedArrayBase,
        elements_kind: TNode_Word32T,
        index: TNode_IntPtrT,
        value: TNode_Object,
        context: TNode_Context,
        slow: *mut CodeAssemblerLabel,
        update_length: KeyedStoreGenericAssembler_UpdateLength,
    ) {
        if update_length as i32 != Self::kDontChangeLength as i32 {
            // Check if the length property is writable. The fast check is only
            // supported for fast properties.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsDictionaryMap(
                    &raw mut (*this).base.base,
                    receiver_map,
                )),
                slow,
                goto_hint::kNone,
            );
            // The length property is non-configurable, so it's guaranteed to always
            // be the first property.
            let descriptors = CodeStubAssembler::LoadMapDescriptors(&raw mut (*this).base.base, receiver_map);
            let details = CodeStubAssembler::LoadDetailsByDescriptorEntry(&raw mut (*this).base.base, descriptors, 0);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32(
                    &raw mut (*this).base.base,
                    TNode_Word32T::new_Uint32T(details),
                    PropertyDetails::kAttributesReadOnlyMask as u32,
                )),
                slow,
                goto_hint::kNone,
            );
        }
        let kHeaderSize: i32 = 7;
        let mut check_double_elements = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut check_double_elements,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _check_double_elements = rt::guard(&raw mut check_double_elements);
        let mut check_cow_elements = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut check_cow_elements,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _check_cow_elements = rt::guard(&raw mut check_cow_elements);
        let elements_map =
            CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode_HeapObject::new_FixedArrayBase(elements));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNotFixedArrayMap(
                &raw mut (*this).base.base,
                TNode_Object::new_Map(elements_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_005a1.p() }),
            )),
            &raw mut check_double_elements,
            goto_hint::kNone,
        );
        // FixedArray backing store -> Smi or object elements.
        let offset = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
            &raw mut (*this).base.base,
            index,
            PACKED_ELEMENTS,
            kHeaderSize,
        );
        if !Self::IsDefineKeyedOwnInLiteral(this) {
            // Check if we're about to overwrite the hole. We can safely do that
            // only if there can be no setters on the prototype chain.
            // If we know that we're storing beyond the previous array length, we
            // can skip the hole check (and always assume the hole).
            {
                let mut hole_check_passed = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut hole_check_passed,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _hole_check_passed = rt::guard(&raw mut hole_check_passed);
                if update_length as i32 == Self::kDontChangeLength as i32 {
                    let element = CodeAssembler_CheckedNode_Object_0::to_TNode_Object_Object(&mut CodeAssembler::Cast(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeAssembler::Load_Node_ptr(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            MachineType::AnyTagged(),
                            elements.to_Node_ptr(),
                            offset.to_Node_ptr(),
                        ),
                        rt::EMPTY.as_ptr(),
                    ));
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNotTheHole(
                            &raw mut (*this).base.base,
                            element,
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_39759.p(),
                            }),
                        )),
                        &raw mut hole_check_passed,
                        goto_hint::kNone,
                    );
                }
                Self::BranchIfPrototypesMayHaveReadOnlyElements(this, receiver_map, slow, &raw mut hole_check_passed);
                CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut hole_check_passed);
            }
        }
        // Check if the value we're storing matches the elements_kind. Smis
        // can always be stored.
        {
            let mut non_smi_value = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut non_smi_value,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _non_smi_value = rt::guard(&raw mut non_smi_value);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode_MaybeObject::new_Object(value),
                )),
                &raw mut non_smi_value,
                goto_hint::kNone,
            );
            // If we're about to introduce holes, ensure holey elements.
            if update_length as i32 == Self::kBumpLengthWithGap as i32 {
                Self::TryChangeToHoleyMapMulti(
                    this,
                    receiver,
                    receiver_map,
                    elements_kind,
                    context,
                    PACKED_SMI_ELEMENTS,
                    PACKED_ELEMENTS,
                    slow,
                );
            }
            CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                &raw mut (*this).base.base.base_CodeAssembler,
                machine_representation::kTaggedSigned,
                elements.to_Node_ptr(),
                offset.to_Node_ptr(),
                value.to_Node_ptr(),
            );
            Self::MaybeUpdateLengthAndReturn(this, receiver, index, value, update_length);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut non_smi_value);
        }
        // Check if we already have object elements; just do the store if so.
        {
            let mut must_transition = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut must_transition,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _must_transition = rt::guard(&raw mut must_transition);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeAssembler::Int32LessThanOrEqual(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    elements_kind,
                    TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        HOLEY_SMI_ELEMENTS as i32,
                    )),
                )),
                &raw mut must_transition,
                goto_hint::kNone,
            );
            if update_length as i32 == Self::kBumpLengthWithGap as i32 {
                Self::TryChangeToHoleyMap(this, receiver, receiver_map, elements_kind, context, PACKED_ELEMENTS, slow);
            }
            CodeAssembler::Store_Node_ptr(
                &raw mut (*this).base.base.base_CodeAssembler,
                elements.to_Node_ptr(),
                offset.to_Node_ptr(),
                value.to_Node_ptr(),
            );
            Self::MaybeUpdateLengthAndReturn(this, receiver, index, value, update_length);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut must_transition);
        }
        // Transition to the required ElementsKind.
        {
            let mut transition_to_double = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut transition_to_double,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _transition_to_double = rt::guard(&raw mut transition_to_double);
            let mut transition_to_object = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut transition_to_object,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _transition_to_object = rt::guard(&raw mut transition_to_object);
            let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                &raw mut transition_to_double,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsUndefined(
                    &raw mut (*this).base.base,
                    value,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b694d.p() }),
                )),
                &raw mut transition_to_object,
                goto_hint::kNone,
            );
            Self::TryRewriteElements(
                this,
                receiver,
                receiver_map,
                elements,
                native_context,
                PACKED_SMI_ELEMENTS,
                HOLEY_DOUBLE_ELEMENTS,
                slow,
            );
            // Reload migrated elements.
            let double_elements = CodeStubAssembler::LoadElements(&raw mut (*this).base.base, receiver);
            let double_offset = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
                &raw mut (*this).base.base,
                index,
                PACKED_DOUBLE_ELEMENTS,
                kHeaderSize,
            );
            // Make sure we do not store signalling NaNs into double arrays.
            if CodeAssembler::Is64(&raw const (*this).base.base.base_CodeAssembler) {
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    machine_representation::kWord64,
                    double_elements.to_Node_ptr(),
                    double_offset.to_Node_ptr(),
                    CodeAssembler::Uint64Constant(&raw mut (*this).base.base.base_CodeAssembler, kUndefinedNanInt64)
                        .to_Node_ptr(),
                );
            } else {
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    machine_representation::kWord32,
                    double_elements.to_Node_ptr(),
                    double_offset.to_Node_ptr(),
                    CodeAssembler::Uint32Constant(&raw mut (*this).base.base.base_CodeAssembler, kUndefinedNanLower32)
                        .to_Node_ptr(),
                );
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    machine_representation::kWord32,
                    double_elements.to_Node_ptr(),
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        double_offset,
                        CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            kInt32Size as isize,
                        ),
                    )
                    .to_Node_ptr(),
                    CodeAssembler::Uint32Constant(&raw mut (*this).base.base.base_CodeAssembler, kUndefinedNanLower32)
                        .to_Node_ptr(),
                );
            }
            Self::MaybeUpdateLengthAndReturn(this, receiver, index, value, update_length);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut transition_to_double);
            // If we're adding holes at the end, always transition to a holey
            // elements kind, otherwise try to remain packed.
            let target_kind: ElementsKind = if update_length as i32 == Self::kBumpLengthWithGap as i32 {
                HOLEY_DOUBLE_ELEMENTS
            } else {
                PACKED_DOUBLE_ELEMENTS
            };
            Self::TryRewriteElements(
                this,
                receiver,
                receiver_map,
                elements,
                native_context,
                PACKED_SMI_ELEMENTS,
                target_kind,
                slow,
            );
            // Reload migrated elements.
            let double_elements = CodeStubAssembler::LoadElements(&raw mut (*this).base.base, receiver);
            let double_offset = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
                &raw mut (*this).base.base,
                index,
                PACKED_DOUBLE_ELEMENTS,
                kHeaderSize,
            );
            // Make sure we do not store signalling NaNs into double arrays.
            let mut double_value = CodeAssembler::Float64SilenceNaN(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadHeapNumberValue(
                    &raw mut (*this).base.base,
                    CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                        &mut CodeAssembler::Cast_Object(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                ),
            );
            CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                &raw mut (*this).base.base.base_CodeAssembler,
                machine_representation::kFloat64,
                double_elements.to_Node_ptr(),
                double_offset.to_Node_ptr(),
                double_value.to_Node_ptr(),
            );
            Self::MaybeUpdateLengthAndReturn(this, receiver, index, value, update_length);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut transition_to_object);
            // If we're adding holes at the end, always transition to a holey
            // elements kind, otherwise try to remain packed.
            let target_kind: ElementsKind =
                if update_length as i32 == Self::kBumpLengthWithGap as i32 { HOLEY_ELEMENTS } else { PACKED_ELEMENTS };
            Self::TryRewriteElements(
                this,
                receiver,
                receiver_map,
                elements,
                native_context,
                PACKED_SMI_ELEMENTS,
                target_kind,
                slow,
            );
            CodeAssembler::Store_Node_ptr(
                &raw mut (*this).base.base.base_CodeAssembler,
                elements.to_Node_ptr(),
                offset.to_Node_ptr(),
                value.to_Node_ptr(),
            );
            Self::MaybeUpdateLengthAndReturn(this, receiver, index, value, update_length);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut check_double_elements);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNotFixedDoubleArrayMap(
                &raw mut (*this).base.base,
                TNode_Object::new_Map(elements_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a67e3.p() }),
            )),
            &raw mut check_cow_elements,
            goto_hint::kNone,
        );
        // FixedDoubleArray backing store -> double elements.
        let offset = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
            &raw mut (*this).base.base,
            index,
            PACKED_DOUBLE_ELEMENTS,
            kHeaderSize,
        );
        if !Self::IsDefineKeyedOwnInLiteral(this) {
            // Check if we're about to overwrite the hole. We can safely do that
            // only if there can be no setters on the prototype chain.
            {
                let mut hole_check_passed = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut hole_check_passed,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _hole_check_passed_2 = rt::guard(&raw mut hole_check_passed);
                // If we know that we're storing beyond the previous array length, we
                // can skip the hole check (and always assume the hole).
                if update_length as i32 == Self::kDontChangeLength as i32 {
                    let mut found_hole = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut found_hole,
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _found_hole = rt::guard(&raw mut found_hole);
                    CodeStubAssembler::LoadDoubleWithUndefinedAndHoleCheck(
                        &raw mut (*this).base.base,
                        TNode_Object::new_FixedArrayBase(elements),
                        offset,
                        &raw mut hole_check_passed,
                        &raw mut found_hole,
                        MachineType::None_(),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut hole_check_passed);
                    CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut found_hole);
                }
                Self::BranchIfPrototypesMayHaveReadOnlyElements(this, receiver_map, slow, &raw mut hole_check_passed);
                CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut hole_check_passed);
            }
        }
        // Try to store the value as a double.
        {
            let mut non_number_value = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut non_number_value,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _non_number_value = rt::guard(&raw mut non_number_value);
            let mut undefined_value = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut undefined_value,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _undefined_value = rt::guard(&raw mut undefined_value);
            let mut double_value = CodeStubAssembler::TryTaggedToFloat64(
                &raw mut (*this).base.base,
                value,
                &raw mut undefined_value,
                &raw mut non_number_value,
            );
            // Make sure we do not store signalling NaNs into double arrays.
            double_value =
                CodeAssembler::Float64SilenceNaN(&raw mut (*this).base.base.base_CodeAssembler, double_value);
            // If we're about to introduce holes, ensure holey elements.
            if update_length as i32 == Self::kBumpLengthWithGap as i32 {
                Self::TryChangeToHoleyMap(
                    this,
                    receiver,
                    receiver_map,
                    elements_kind,
                    context,
                    PACKED_DOUBLE_ELEMENTS,
                    slow,
                );
            }
            CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                &raw mut (*this).base.base.base_CodeAssembler,
                machine_representation::kFloat64,
                elements.to_Node_ptr(),
                offset.to_Node_ptr(),
                double_value.to_Node_ptr(),
            );
            Self::MaybeUpdateLengthAndReturn(this, receiver, index, value, update_length);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut undefined_value);
            // If we're about to introduce undefined, ensure holey elements.
            Self::TryChangeToHoleyMap(
                this,
                receiver,
                receiver_map,
                elements_kind,
                context,
                PACKED_DOUBLE_ELEMENTS,
                slow,
            );
            if CodeAssembler::Is64(&raw const (*this).base.base.base_CodeAssembler) {
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    machine_representation::kWord64,
                    elements.to_Node_ptr(),
                    offset.to_Node_ptr(),
                    CodeAssembler::Uint64Constant(&raw mut (*this).base.base.base_CodeAssembler, kUndefinedNanInt64)
                        .to_Node_ptr(),
                );
            } else {
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    machine_representation::kWord32,
                    elements.to_Node_ptr(),
                    offset.to_Node_ptr(),
                    CodeAssembler::Uint32Constant(&raw mut (*this).base.base.base_CodeAssembler, kUndefinedNanLower32)
                        .to_Node_ptr(),
                );
                CodeAssembler::StoreNoWriteBarrier_Node_ptr(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    machine_representation::kWord32,
                    elements.to_Node_ptr(),
                    CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        offset,
                        CodeAssembler::IntPtrConstant(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            kInt32Size as isize,
                        ),
                    )
                    .to_Node_ptr(),
                    CodeAssembler::Uint32Constant(&raw mut (*this).base.base.base_CodeAssembler, kUndefinedNanLower32)
                        .to_Node_ptr(),
                );
            }
            Self::MaybeUpdateLengthAndReturn(this, receiver, index, value, update_length);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut non_number_value);
        }
        // Transition to object elements.
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let target_kind: ElementsKind =
            if update_length as i32 == Self::kBumpLengthWithGap as i32 { HOLEY_ELEMENTS } else { PACKED_ELEMENTS };
        Self::TryRewriteElements(
            this,
            receiver,
            receiver_map,
            elements,
            native_context,
            PACKED_DOUBLE_ELEMENTS,
            target_kind,
            slow,
        );
        // Reload migrated elements.
        let fast_elements = CodeStubAssembler::LoadElements(&raw mut (*this).base.base, receiver);
        let fast_offset = CodeStubAssembler::ElementOffsetFromIndex_IntPtrT(
            &raw mut (*this).base.base,
            index,
            PACKED_ELEMENTS,
            kHeaderSize,
        );
        CodeAssembler::Store_Node_ptr(
            &raw mut (*this).base.base.base_CodeAssembler,
            fast_elements.to_Node_ptr(),
            fast_offset.to_Node_ptr(),
            value.to_Node_ptr(),
        );
        Self::MaybeUpdateLengthAndReturn(this, receiver, index, value, update_length);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut check_cow_elements);
        // TODO(jkummerow): Use GrowElementsCapacity instead of bailing out.
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, slow);
    }

    pub unsafe fn EmitGenericElementStore(
        this: *mut Self,
        receiver: TNode_JSObject,
        receiver_map: TNode_Map,
        instance_type: TNode_Uint16T,
        index: TNode_IntPtrT,
        value: TNode_Object,
        context: TNode_Context,
        slow: *mut CodeAssemblerLabel,
    ) {
        let mut if_fast = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_fast,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast = rt::guard(&raw mut if_fast);
        let mut if_in_bounds = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_in_bounds,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_in_bounds = rt::guard(&raw mut if_in_bounds);
        let mut if_increment_length_by_one = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_increment_length_by_one,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_increment_length_by_one = rt::guard(&raw mut if_increment_length_by_one);
        let mut if_bump_length_with_gap = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_bump_length_with_gap,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_bump_length_with_gap = rt::guard(&raw mut if_bump_length_with_gap);
        let mut if_grow = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_grow,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_grow = rt::guard(&raw mut if_grow);
        let mut if_nonfast = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_nonfast,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_nonfast = rt::guard(&raw mut if_nonfast);
        let mut if_typed_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_typed_array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_typed_array = rt::guard(&raw mut if_typed_array);
        let mut if_dictionary = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_dictionary,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_dictionary = rt::guard(&raw mut if_dictionary);
        let elements = CodeStubAssembler::LoadElements(&raw mut (*this).base.base, receiver);
        let elements_kind = CodeStubAssembler::LoadMapElementsKind(&raw mut (*this).base.base, receiver_map);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsFastElementsKind_TNode_Int32T(
                &raw mut (*this).base.base,
                elements_kind,
            )),
            &raw mut if_fast,
            &raw mut if_nonfast,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_fast);
        let mut if_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_array = rt::guard(&raw mut if_array);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSArrayInstanceType(
                &raw mut (*this).base.base,
                TNode_Int32T::new_Uint16T(instance_type),
            )),
            &raw mut if_array,
            goto_hint::kNone,
        );
        let capacity = CodeStubAssembler::LoadFixedArrayBaseLength(&raw mut (*this).base.base, elements);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(index),
                TNode_WordT::new_IntPtrT(capacity),
            )),
            &raw mut if_in_bounds,
            &raw mut if_grow,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_array);
        let length = CodeStubAssembler::PositiveSmiUntag(
            &raw mut (*this).base.base,
            CodeStubAssembler::LoadFastJSArrayLength(
                &raw mut (*this).base.base,
                CodeAssembler_CheckedNode_JSObject_1::to_TNode_JSArray_JSArray(&mut CodeAssembler::Cast_JSObject(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(index),
                TNode_WordT::new_IntPtrT(length),
            )),
            &raw mut if_in_bounds,
            goto_hint::kNone,
        );
        let capacity = CodeStubAssembler::LoadFixedArrayBaseLength(&raw mut (*this).base.base, elements);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::UintPtrGreaterThanOrEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(index),
                TNode_WordT::new_IntPtrT(capacity),
            )),
            &raw mut if_grow,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::WordEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_WordT::new_IntPtrT(index),
                TNode_WordT::new_IntPtrT(length),
            )),
            &raw mut if_increment_length_by_one,
            &raw mut if_bump_length_with_gap,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_in_bounds);
        Self::StoreElementWithCapacity(
            this,
            receiver,
            receiver_map,
            elements,
            TNode_Word32T::new_Int32T(elements_kind),
            index,
            value,
            context,
            slow,
            Self::kDontChangeLength,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_increment_length_by_one);
        Self::StoreElementWithCapacity(
            this,
            receiver,
            receiver_map,
            elements,
            TNode_Word32T::new_Int32T(elements_kind),
            index,
            value,
            context,
            slow,
            Self::kIncrementLengthByOne,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_bump_length_with_gap);
        Self::StoreElementWithCapacity(
            this,
            receiver,
            receiver_map,
            elements,
            TNode_Word32T::new_Int32T(elements_kind),
            index,
            value,
            context,
            slow,
            Self::kBumpLengthWithGap,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_grow);
        CodeAssembler::Comment(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Grow backing store".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bc3bb.p() }),
            ),
        );
        // TODO(jkummerow): Support inline backing store growth.
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, slow);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_nonfast);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Int32GreaterThanOrEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
                )),
            )),
            &raw mut if_typed_array,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_Word32T::new_Int32T(elements_kind),
                TNode_Word32T::new_Int32T(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    DICTIONARY_ELEMENTS as i32,
                )),
            )),
            &raw mut if_dictionary,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, slow);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_dictionary);
        CodeAssembler::Comment(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Dictionary".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a2866.p() }),
            ),
        );
        // TODO(jkummerow): Support storing to dictionary elements.
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, slow);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_typed_array);
        CodeAssembler::Comment(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Typed array".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3e6cf.p() }),
            ),
        );
        // TODO(jkummerow): Support typed arrays. Note: RAB / GSAB backed typed
        // arrays end up here too.
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, slow);
    }

    pub unsafe fn LookupPropertyOnPrototypeChain(
        this: *mut Self,
        receiver_map: TNode_Map,
        name: TNode_Name,
        accessor: *mut CodeAssemblerLabel,
        var_accessor_pair: *mut TypedCodeAssemblerVariable_Object,
        var_accessor_holder: *mut TypedCodeAssemblerVariable_HeapObject,
        readonly: *mut CodeAssemblerLabel,
        bailout: *mut CodeAssemblerLabel,
    ) {
        let mut ok_to_write = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut ok_to_write,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _ok_to_write = rt::guard(&raw mut ok_to_write);
        let mut var_holder = rt::room!(TypedCodeAssemblerVariable_HeapObject);
        TypedCodeAssemblerVariable_HeapObject::ctor(&raw mut var_holder, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_holder = rt::guard(&raw mut var_holder);
        let mut var_holder_map = rt::room!(TypedCodeAssemblerVariable_Map);
        TypedCodeAssemblerVariable_Map::ctor(&raw mut var_holder_map, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_holder_map = rt::guard(&raw mut var_holder_map);
        TypedCodeAssemblerVariable_HeapObject::op_assign(
            &raw mut var_holder,
            TNode_HeapObject::new_JSPrototype(CodeStubAssembler::LoadMapPrototype(
                &raw mut (*this).base.base,
                receiver_map,
            )),
        );
        TypedCodeAssemblerVariable_Map::op_assign(
            &raw mut var_holder_map,
            CodeStubAssembler::LoadMap(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable_HeapObject::value(&raw const var_holder),
            ),
        );
        let mut loop_ = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            &raw mut loop_,
            &raw mut (*this).base.base.base_CodeAssembler,
            initializer_list_CodeAssemblerVariable_ptr {
                __begin_: &[
                    &raw mut var_holder as *mut CodeAssemblerVariable,
                    &raw mut var_holder_map as *mut CodeAssemblerVariable,
                ] as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(&raw mut loop_);
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut loop_);
        {
            let holder = TypedCodeAssemblerVariable_HeapObject::value(&raw const var_holder);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNull(
                    &raw mut (*this).base.base,
                    TNode_Object::new_HeapObject(holder),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4f79e.p() }),
                )),
                &raw mut ok_to_write,
                goto_hint::kNone,
            );
            let holder_map = TypedCodeAssemblerVariable_Map::value(&raw const var_holder_map);
            let instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, holder_map);
            let mut next_proto = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut next_proto,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_proto = rt::guard(&raw mut next_proto);
            {
                let mut found = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut found,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _found = rt::guard(&raw mut found);
                let mut found_fast = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut found_fast,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _found_fast = rt::guard(&raw mut found_fast);
                let mut found_dict = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut found_dict,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _found_dict = rt::guard(&raw mut found_dict);
                let mut found_global = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut found_global,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _found_global = rt::guard(&raw mut found_global);
                let mut var_meta_storage = rt::room!(TypedCodeAssemblerVariable_HeapObject);
                TypedCodeAssemblerVariable_HeapObject::ctor(
                    &raw mut var_meta_storage,
                    &raw mut (*this).base.base.base_CodeAssembler,
                );
                let _var_meta_storage = rt::guard(&raw mut var_meta_storage);
                let mut var_entry = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
                TypedCodeAssemblerVariable_IntPtrT::ctor(
                    &raw mut var_entry,
                    &raw mut (*this).base.base.base_CodeAssembler,
                );
                let _var_entry = rt::guard(&raw mut var_entry);
                CodeStubAssembler::TryLookupProperty(
                    &raw mut (*this).base.base,
                    holder,
                    holder_map,
                    TNode_Int32T::new_Uint16T(instance_type),
                    name,
                    &raw mut found_fast,
                    &raw mut found_dict,
                    &raw mut found_global,
                    &raw mut var_meta_storage,
                    &raw mut var_entry,
                    &raw mut next_proto,
                    bailout,
                );
                CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut found_fast);
                let descriptors = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_DescriptorArray_DescriptorArray(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_HeapObject::value(&raw const var_meta_storage),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let name_index = TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_entry);
                let details =
                    CodeStubAssembler::LoadDetailsByKeyIndex(&raw mut (*this).base.base, descriptors, name_index);
                AccessorAssembler::JumpIfDataProperty(
                    this as *mut AccessorAssembler,
                    details,
                    &raw mut ok_to_write,
                    readonly,
                );
                // Accessor case.
                // TODO(jkummerow): Implement a trimmed-down
                // LoadAccessorFromFastObject.
                CodeStubAssembler::LoadPropertyFromFastObject(
                    &raw mut (*this).base.base,
                    holder,
                    holder_map,
                    descriptors,
                    name_index,
                    details,
                    var_accessor_pair,
                );
                TypedCodeAssemblerVariable_HeapObject::op_assign(var_accessor_holder, holder);
                CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, accessor);
                CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut found_dict);
                let dictionary = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NameDictionary_NameDictionary(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_HeapObject::value(&raw const var_meta_storage),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let entry = TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_entry);
                let details = CodeStubAssembler::LoadDetailsByKeyIndex_NameDictionary(
                    &raw mut (*this).base.base,
                    dictionary,
                    entry,
                );
                AccessorAssembler::JumpIfDataProperty(
                    this as *mut AccessorAssembler,
                    details,
                    &raw mut ok_to_write,
                    readonly,
                );
                if !accessor.is_null() {
                    // Accessor case.
                    TypedCodeAssemblerVariable_Object::op_assign(
                        var_accessor_pair,
                        CodeStubAssembler::LoadValueByKeyIndex_NameDictionary(
                            &raw mut (*this).base.base,
                            dictionary,
                            entry,
                        ),
                    );
                    TypedCodeAssemblerVariable_HeapObject::op_assign(var_accessor_holder, holder);
                    CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, accessor);
                } else {
                    CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut ok_to_write);
                }
                CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut found_global);
                let dictionary = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_GlobalDictionary_GlobalDictionary(
                    &mut CodeAssembler::Cast_HeapObject(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_HeapObject::value(&raw const var_meta_storage),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let entry = TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_entry);
                let property_cell = CodeAssembler_CheckedNode_Object_1::to_TNode_PropertyCell_PropertyCell(
                    &mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeStubAssembler::LoadValueByKeyIndex_GlobalDictionary(
                            &raw mut (*this).base.base,
                            dictionary,
                            entry,
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let value = CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode_HeapObject::new_PropertyCell(property_cell),
                    offset_of!(PropertyCell, value_) as i32,
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedEqual(
                        &raw mut (*this).base.base,
                        TNode_0ae0::new_Object(value),
                        TNode_0ae0::new_ReadOnly_TheHole(CodeStubAssembler::TheHoleConstant(
                            &raw mut (*this).base.base,
                        )),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_13482.p(),
                        }),
                    )),
                    &raw mut next_proto,
                    goto_hint::kNone,
                );
                let details = CodeAssembler::Unsigned_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_Word32T::new_Int32T(CodeStubAssembler::LoadAndUntagToWord32ObjectField(
                        &raw mut (*this).base.base,
                        TNode_HeapObject::new_PropertyCell(property_cell),
                        offset_of!(PropertyCell, property_details_raw_) as i32,
                    )),
                );
                AccessorAssembler::JumpIfDataProperty(
                    this as *mut AccessorAssembler,
                    details,
                    &raw mut ok_to_write,
                    readonly,
                );
                if !accessor.is_null() {
                    // Accessor case.
                    TypedCodeAssemblerVariable_Object::op_assign(var_accessor_pair, value);
                    TypedCodeAssemblerVariable_HeapObject::op_assign(var_accessor_holder, holder);
                    CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, accessor);
                } else {
                    CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut ok_to_write);
                }
            }
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut next_proto);
            // Bailout if it can be an integer indexed exotic case.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSTypedArrayInstanceType(
                    &raw mut (*this).base.base,
                    TNode_Int32T::new_Uint16T(instance_type),
                )),
                bailout,
                goto_hint::kNone,
            );
            let proto = TNode_HeapObject::new_JSPrototype(CodeStubAssembler::LoadMapPrototype(
                &raw mut (*this).base.base,
                holder_map,
            ));
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsNull(
                    &raw mut (*this).base.base,
                    TNode_Object::new_HeapObject(proto),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d2bdb.p() }),
                )),
                &raw mut ok_to_write,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable_HeapObject::op_assign(&raw mut var_holder, proto);
            TypedCodeAssemblerVariable_Map::op_assign(
                &raw mut var_holder_map,
                CodeStubAssembler::LoadMap(&raw mut (*this).base.base, proto),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut loop_);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut ok_to_write);
    }

    pub unsafe fn FindCandidateStoreICTransitionMapHandler(
        this: *mut Self,
        map: TNode_Map,
        name: TNode_Name,
        slow: *mut CodeAssemblerLabel,
    ) -> TNode_Map {
        let mut var_transition_map = rt::room!(TypedCodeAssemblerVariable_Map);
        TypedCodeAssemblerVariable_Map::ctor(
            &raw mut var_transition_map,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_transition_map = rt::guard(&raw mut var_transition_map);
        let mut simple_transition = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut simple_transition,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _simple_transition = rt::guard(&raw mut simple_transition);
        let mut transition_array = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut transition_array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _transition_array = rt::guard(&raw mut transition_array);
        let mut found_handler_candidate = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut found_handler_candidate,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _found_handler_candidate = rt::guard(&raw mut found_handler_candidate);
        let maybe_handler = CodeStubAssembler::LoadMaybeWeakObjectField(
            &raw mut (*this).base.base,
            TNode_HeapObject::new_Map(map),
            offset_of!(Map, transitions_or_prototype_info_) as i32,
        );
        let mut var_transition_map_or_array = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(
            &raw mut var_transition_map_or_array,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_transition_map_or_array = rt::guard(&raw mut var_transition_map_or_array);
        CodeStubAssembler::DispatchMaybeObject(
            &raw mut (*this).base.base,
            maybe_handler,
            slow,
            slow,
            &raw mut simple_transition,
            &raw mut transition_array,
            &raw mut var_transition_map_or_array,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut simple_transition);
        TypedCodeAssemblerVariable_Map::op_assign(
            &raw mut var_transition_map,
            CodeAssembler_CheckedNode_Object_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_Object(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable_Object::value(&raw const var_transition_map_or_array),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut found_handler_candidate);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut transition_array);
        {
            let maybe_handler_map = CodeStubAssembler::LoadMap(
                &raw mut (*this).base.base,
                CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_Object::value(&raw const var_transition_map_or_array),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsTransitionArrayMap(
                    &raw mut (*this).base.base,
                    TNode_Object::new_Map(maybe_handler_map),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f2c39.p() }),
                )),
                slow,
                goto_hint::kNone,
            );
            let mut var_name_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(
                &raw mut var_name_index,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_name_index = rt::guard(&raw mut var_name_index);
            let mut if_found_candidate = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut if_found_candidate,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_found_candidate = rt::guard(&raw mut if_found_candidate);
            let transitions = CodeAssembler_CheckedNode_Object_1::to_TNode_TransitionArray_TransitionArray(
                &mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable_Object::value(&raw const var_transition_map_or_array),
                    rt::EMPTY.as_ptr(),
                ),
            );
            CodeStubAssembler::TransitionLookup(
                &raw mut (*this).base.base,
                name,
                transitions,
                &raw mut if_found_candidate,
                &raw mut var_name_index,
                slow,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_found_candidate);
            // Given that
            // 1) transitions with the same name are ordered in the transition
            //    array by PropertyKind and then by PropertyAttributes values,
            // 2) kData < kAccessor,
            // 3) NONE == 0,
            // 4) properties with private symbol names are guaranteed to be
            //    non-enumerable (so DONT_ENUM bit in attributes is always set),
            // the resulting map of transitioning store if it exists in the
            // transition array is expected to be the first among the transitions
            // with the same name.
            // See TransitionArray::CompareDetails() for details.
            let kKeyToTargetOffset: i32 =
                (TransitionArray::kEntryTargetIndex - TransitionArray::kEntryKeyIndex) * kTaggedSize;
            TypedCodeAssemblerVariable_Map::op_assign(
                &raw mut var_transition_map,
                CodeAssembler_CheckedNode_HeapObject_1::to_TNode_Map_Map(&mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::GetHeapObjectAssumeWeak(
                        &raw mut (*this).base.base,
                        CodeStubAssembler::LoadArrayElement_TransitionArray_2c96(
                            &raw mut (*this).base.base,
                            transitions,
                            WeakFixedArray::OffsetOfDataStart_WeakFixedArray(),
                            TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index),
                            kKeyToTargetOffset,
                        ),
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut found_handler_candidate);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut found_handler_candidate);
        TypedCodeAssemblerVariable_Map::value(&raw const var_transition_map)
    }

    pub unsafe fn EmitGenericPropertyStore_ExitPoint_ptr(
        this: *mut Self,
        receiver: TNode_JSReceiver,
        receiver_map: TNode_Map,
        instance_type: TNode_Uint16T,
        p: *const AccessorAssembler_StoreICParameters,
        exit_point: *mut ExitPoint,
        slow: *mut CodeAssemblerLabel,
        maybe_language_mode: Maybe_LanguageMode,
        use_stub_cache: KeyedStoreGenericAssembler_UseStubCache,
    ) {
        let mut var_accessor_pair = rt::room!(TypedCodeAssemblerVariable_Object);
        TypedCodeAssemblerVariable_Object::ctor(
            &raw mut var_accessor_pair,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_accessor_pair = rt::guard(&raw mut var_accessor_pair);
        let mut var_accessor_holder = rt::room!(TypedCodeAssemblerVariable_HeapObject);
        TypedCodeAssemblerVariable_HeapObject::ctor(
            &raw mut var_accessor_holder,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_accessor_holder = rt::guard(&raw mut var_accessor_holder);
        let mut fast_properties = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut fast_properties,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _fast_properties = rt::guard(&raw mut fast_properties);
        let mut dictionary_properties = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut dictionary_properties,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _dictionary_properties = rt::guard(&raw mut dictionary_properties);
        let mut accessor = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut accessor,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _accessor = rt::guard(&raw mut accessor);
        let mut readonly = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut readonly,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _readonly = rt::guard(&raw mut readonly);
        let mut try_stub_cache = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut try_stub_cache,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _try_stub_cache = rt::guard(&raw mut try_stub_cache);
        let bitfield3 = CodeStubAssembler::LoadMapBitField3(&raw mut (*this).base.base, receiver_map);
        let name = CodeAssembler_CheckedNode_Object_1::to_TNode_Name_Name(&mut CodeAssembler::Cast_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            AccessorAssembler_StoreICParameters::name(p),
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_bool_21_1(
                &raw mut (*this).base.base,
                TNode_Word32T::new_Uint32T(bitfield3),
            )),
            &raw mut dictionary_properties,
            &raw mut fast_properties,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut fast_properties);
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"fast property store".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8470f.p() }),
                ),
            );
            let descriptors = CodeStubAssembler::LoadMapDescriptors(&raw mut (*this).base.base, receiver_map);
            let mut descriptor_found = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut descriptor_found,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _descriptor_found = rt::guard(&raw mut descriptor_found);
            let mut lookup_transition = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut lookup_transition,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _lookup_transition = rt::guard(&raw mut lookup_transition);
            let mut var_name_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(
                &raw mut var_name_index,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_name_index = rt::guard(&raw mut var_name_index);
            CodeStubAssembler::DescriptorLookup(
                &raw mut (*this).base.base,
                name,
                descriptors,
                bitfield3,
                if Self::IsAnyDefineOwn(this) { slow } else { &raw mut descriptor_found },
                &raw mut var_name_index,
                &raw mut lookup_transition,
            );
            // When dealing with class fields defined with DefineKeyedOwnIC or
            // DefineNamedOwnIC, use the slow path to check the existing property.
            if !Self::IsAnyDefineOwn(this) {
                CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut descriptor_found);
                {
                    let name_index = TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index);
                    let details =
                        CodeStubAssembler::LoadDetailsByKeyIndex(&raw mut (*this).base.base, descriptors, name_index);
                    let mut data_property = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut data_property,
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _data_property = rt::guard(&raw mut data_property);
                    AccessorAssembler::JumpIfDataProperty(
                        this as *mut AccessorAssembler,
                        details,
                        &raw mut data_property,
                        if Self::ShouldReconfigureExisting(this) {
                            std::ptr::null_mut::<CodeAssemblerLabel>()
                        } else {
                            &raw mut readonly
                        },
                    );
                    if Self::ShouldCallSetter(this) {
                        // Accessor case.
                        // TODO(jkummerow): Implement a trimmed-down
                        // LoadAccessorFromFastObject.
                        CodeStubAssembler::LoadPropertyFromFastObject(
                            &raw mut (*this).base.base,
                            TNode_HeapObject::new_JSReceiver(receiver),
                            receiver_map,
                            descriptors,
                            name_index,
                            details,
                            &raw mut var_accessor_pair,
                        );
                        TypedCodeAssemblerVariable_HeapObject::op_assign(
                            &raw mut var_accessor_holder,
                            TNode_HeapObject::new_JSReceiver(receiver),
                        );
                        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut accessor);
                    } else {
                        // Handle accessor to data property reconfiguration in runtime.
                        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, slow);
                    }
                    CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut data_property);
                    CodeStubAssembler::CheckForAssociatedProtector(&raw mut (*this).base.base, name, slow);
                    AccessorAssembler::OverwriteExistingFastDataProperty(
                        this as *mut AccessorAssembler,
                        TNode_HeapObject::new_JSReceiver(receiver),
                        receiver_map,
                        descriptors,
                        name_index,
                        details,
                        AccessorAssembler_StoreICParameters::value(p),
                        slow,
                        false,
                    );
                    ExitPoint::Return(exit_point, AccessorAssembler_StoreICParameters::value(p));
                }
            }
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut lookup_transition);
            CodeAssembler::Comment(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"lookup transition".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_67fcb.p() }),
                ),
            );
            CodeStubAssembler::CheckForAssociatedProtector(&raw mut (*this).base.base, name, slow);
            let if_not_found: *mut CodeAssemblerLabel =
                if use_stub_cache as i32 == Self::kUseStubCache as i32 { &raw mut try_stub_cache } else { slow };
            let transition_map = Self::FindCandidateStoreICTransitionMapHandler(this, receiver_map, name, if_not_found);
            // Validate the transition handler candidate and apply the transition.
            let mut flags: AccessorAssembler_StoreTransitionMapFlags = AccessorAssembler::kValidateTransitionHandler;
            if Self::ShouldCheckPrototypeValidity(this) {
                flags = (flags as i32 | AccessorAssembler::kCheckPrototypeValidity as i32)
                    as AccessorAssembler_StoreTransitionMapFlags;
            }
            AccessorAssembler::HandleStoreICTransitionMapHandlerCase(
                this as *mut AccessorAssembler,
                p,
                transition_map,
                slow,
                flags,
            );
            ExitPoint::Return(exit_point, AccessorAssembler_StoreICParameters::value(p));
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut dictionary_properties);
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"dictionary property store".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a3443.p() }),
                ),
            );
            let mut var_name_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
            TypedCodeAssemblerVariable_IntPtrT::ctor(
                &raw mut var_name_index,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_name_index_2 = rt::guard(&raw mut var_name_index);
            let mut dictionary_found = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut dictionary_found,
                &raw mut (*this).base.base.base_CodeAssembler,
                &raw mut var_name_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _dictionary_found = rt::guard(&raw mut dictionary_found);
            let mut not_found = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut not_found,
                &raw mut (*this).base.base.base_CodeAssembler,
                &raw mut var_name_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _not_found = rt::guard(&raw mut not_found);
            let properties = CodeAssembler_CheckedNode_HeapObject_1::to_TNode_NameDictionary_NameDictionary(
                &mut CodeAssembler::Cast_HeapObject(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::LoadSlowProperties(&raw mut (*this).base.base, receiver),
                    rt::EMPTY.as_ptr(),
                ),
            );
            // When dealing with class fields defined with DefineKeyedOwnIC or
            // DefineNamedOwnIC, use the slow path to check the existing property.
            CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                &raw mut (*this).base.base,
                properties,
                name,
                if Self::IsAnyDefineOwn(this) { slow } else { &raw mut dictionary_found },
                &raw mut var_name_index,
                &raw mut not_found,
                CodeStubAssembler::kFindExistingOrInsertionIndex,
            );
            if !Self::IsAnyDefineOwn(this) {
                CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut dictionary_found);
                {
                    let mut check_const = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut check_const,
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _check_const = rt::guard(&raw mut check_const);
                    let mut overwrite = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut overwrite,
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _overwrite = rt::guard(&raw mut overwrite);
                    let mut done = rt::room!(CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        &raw mut done,
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _done = rt::guard(&raw mut done);
                    let details = CodeStubAssembler::LoadDetailsByKeyIndex_NameDictionary(
                        &raw mut (*this).base.base,
                        properties,
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index),
                    );
                    AccessorAssembler::JumpIfDataProperty(
                        this as *mut AccessorAssembler,
                        details,
                        &raw mut check_const,
                        if Self::ShouldReconfigureExisting(this) {
                            std::ptr::null_mut::<CodeAssemblerLabel>()
                        } else {
                            &raw mut readonly
                        },
                    );
                    if Self::ShouldCallSetter(this) {
                        // Accessor case.
                        TypedCodeAssemblerVariable_Object::op_assign(
                            &raw mut var_accessor_pair,
                            CodeStubAssembler::LoadValueByKeyIndex_NameDictionary(
                                &raw mut (*this).base.base,
                                properties,
                                TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index),
                            ),
                        );
                        TypedCodeAssemblerVariable_HeapObject::op_assign(
                            &raw mut var_accessor_holder,
                            TNode_HeapObject::new_JSReceiver(receiver),
                        );
                        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut accessor);
                    } else {
                        // We must reconfigure an accessor property to a data property
                        // here, let the runtime take care of that.
                        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, slow);
                    }
                    CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut check_const);
                    CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut overwrite);
                    CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut overwrite);
                    CodeStubAssembler::CheckForAssociatedProtector(&raw mut (*this).base.base, name, slow);
                    CodeStubAssembler::StoreValueByKeyIndex_NameDictionary(
                        &raw mut (*this).base.base,
                        properties,
                        TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_name_index),
                        AccessorAssembler_StoreICParameters::value(p),
                        UPDATE_WRITE_BARRIER,
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut done);
                    CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut done);
                    ExitPoint::Return(exit_point, AccessorAssembler_StoreICParameters::value(p));
                }
            }
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut not_found);
            {
                // TODO(jkummerow): Also add support to correctly handle integer exotic
                // cases for typed arrays and remove this check here.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSTypedArrayMap(
                        &raw mut (*this).base.base,
                        receiver_map,
                    )),
                    slow,
                    goto_hint::kNone,
                );
                CodeStubAssembler::CheckForAssociatedProtector(&raw mut (*this).base.base, name, slow);
                let mut extensible = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut extensible,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _extensible = rt::guard(&raw mut extensible);
                let mut is_private_symbol = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut is_private_symbol,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _is_private_symbol = rt::guard(&raw mut is_private_symbol);
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                        &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                        TNode_HeapObject::new_Name(name),
                    )),
                    &raw mut is_private_symbol,
                    goto_hint::kNone,
                );
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSetWord32_BitField_bool_27_1(
                        &raw mut (*this).base.base,
                        TNode_Word32T::new_Uint32T(bitfield3),
                    )),
                    &raw mut extensible,
                    slow,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut is_private_symbol);
                // For private names, we miss to the runtime which will throw.
                // For private symbols, we extend and store an own property.
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsAnyPrivateName(
                        &raw mut (*this).base.base,
                        CodeAssembler_CheckedNode_Name_1::to_TNode_Symbol_Symbol(&mut CodeAssembler::Cast_Name(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            name,
                            rt::EMPTY.as_ptr(),
                        )),
                    )),
                    slow,
                    &raw mut extensible,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut extensible);
                if Self::ShouldCheckPrototype(this) {
                    Self::LookupPropertyOnPrototypeChain(
                        this,
                        receiver_map,
                        name,
                        &raw mut accessor,
                        &raw mut var_accessor_pair,
                        &raw mut var_accessor_holder,
                        if Self::ShouldReconfigureExisting(this) {
                            std::ptr::null_mut::<CodeAssemblerLabel>()
                        } else {
                            &raw mut readonly
                        },
                        slow,
                    );
                }
                let mut add_dictionary_property_slow = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut add_dictionary_property_slow,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _add_dictionary_property_slow = rt::guard(&raw mut add_dictionary_property_slow);
                AccessorAssembler::InvalidateValidityCellIfPrototype(
                    this as *mut AccessorAssembler,
                    receiver_map,
                    optional_TNode_Uint32T::new_TNode_Uint32T_ref_0(bitfield3),
                );
                AccessorAssembler::UpdateMayHaveInterestingProperty(this as *mut AccessorAssembler, properties, name);
                CodeStubAssembler::AddToDictionary_NameDictionary(
                    &raw mut (*this).base.base,
                    properties,
                    name,
                    AccessorAssembler_StoreICParameters::value(p),
                    &raw mut add_dictionary_property_slow,
                    optional_TNode_IntPtrT::new_TNode_IntPtrT_0(TypedCodeAssemblerVariable_IntPtrT::value(
                        &raw const var_name_index,
                    )),
                );
                ExitPoint::Return(exit_point, AccessorAssembler_StoreICParameters::value(p));
                CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut add_dictionary_property_slow);
                ExitPoint::ReturnCallRuntime_TNode_JSAny_c66d(
                    exit_point,
                    Runtime::kAddDictionaryProperty,
                    AccessorAssembler_StoreICParameters::context(p),
                    AccessorAssembler_StoreICParameters::receiver(p),
                    name,
                    AccessorAssembler_StoreICParameters::value(p),
                );
            }
        }
        if Self::ShouldCallSetter(this) {
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut accessor);
            {
                let mut not_callable = rt::room!(CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    &raw mut not_callable,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _not_callable = rt::guard(&raw mut not_callable);
                let accessor_pair = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                    &mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TypedCodeAssemblerVariable_Object::value(&raw const var_accessor_pair),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(TorqueGeneratedExportedMacrosAssembler::IsAccessorInfo(
                        &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                        accessor_pair,
                    )),
                    slow,
                    goto_hint::kNone,
                );
                let setter = CodeAssembler_CheckedNode_Object_1::to_TNode_HeapObject_HeapObject(
                    &mut CodeAssembler::Cast_Object(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeStubAssembler::LoadAccessorPairSetter(
                            &raw mut (*this).base.base,
                            CodeAssembler_CheckedNode_HeapObject_1::to_TNode_AccessorPair_AccessorPair(
                                &mut CodeAssembler::Cast_HeapObject(
                                    &raw mut (*this).base.base.base_CodeAssembler,
                                    accessor_pair,
                                    rt::EMPTY.as_ptr(),
                                ),
                            ),
                        ),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let setter_map = CodeStubAssembler::LoadMap(&raw mut (*this).base.base, setter);
                // FunctionTemplateInfo setters are not supported yet.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsFunctionTemplateInfoMap(
                        &raw mut (*this).base.base,
                        TNode_Object::new_Map(setter_map),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_81f5a.p(),
                        }),
                    )),
                    slow,
                    goto_hint::kNone,
                );
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCallableMap(
                        &raw mut (*this).base.base,
                        setter_map,
                    )),
                    &raw mut not_callable,
                    goto_hint::kNone,
                );
                CodeStubAssembler::Call_HeapObject_TNode_Object(
                    &raw mut (*this).base.base,
                    AccessorAssembler_StoreICParameters::context(p),
                    setter,
                    receiver,
                    AccessorAssembler_StoreICParameters::value(p),
                );
                ExitPoint::Return(exit_point, AccessorAssembler_StoreICParameters::value(p));
                CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut not_callable);
                let mut language_mode = false;
                if Maybe_LanguageMode::To(&raw const maybe_language_mode, &raw mut language_mode) {
                    if language_mode == language_mode::kStrict {
                        ExitPoint::ReturnCallRuntime_TNode_Smi_ab80(
                            exit_point,
                            Runtime::kThrowTypeError,
                            AccessorAssembler_StoreICParameters::context(p),
                            CodeAssembler::SmiConstant_MessageTemplate(
                                &raw mut (*this).base.base.base_CodeAssembler,
                                message_template::kNoSetterInCallback,
                            ),
                            name,
                            TypedCodeAssemblerVariable_HeapObject::value(&raw const var_accessor_holder),
                        );
                    } else {
                        ExitPoint::Return(exit_point, AccessorAssembler_StoreICParameters::value(p));
                    }
                } else {
                    CodeAssembler::CallRuntime_Object_TNode_Smi_cc21(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        Runtime::kThrowTypeErrorIfStrict,
                        TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                        CodeAssembler::SmiConstant_MessageTemplate(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            message_template::kNoSetterInCallback,
                        ),
                        name,
                        TypedCodeAssemblerVariable_HeapObject::value(&raw const var_accessor_holder),
                    );
                    ExitPoint::Return(exit_point, AccessorAssembler_StoreICParameters::value(p));
                }
            }
        }
        if !Self::ShouldReconfigureExisting(this) && !Self::IsAnyDefineOwn(this) {
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut readonly);
            let mut language_mode = false;
            if Maybe_LanguageMode::To(&raw const maybe_language_mode, &raw mut language_mode) {
                if language_mode == language_mode::kStrict {
                    let type_ = CodeStubAssembler::Typeof(
                        &raw mut (*this).base.base,
                        TNode_Object::new_JSAny(AccessorAssembler_StoreICParameters::receiver(p)),
                        optional_TNode_UintPtrT::new(),
                        optional_TNode_HeapObject::new(),
                    );
                    CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
                        &raw mut (*this).base.base,
                        AccessorAssembler_StoreICParameters::context(p),
                        message_template::kStrictReadOnlyProperty,
                        optional_TNode_Object::new_TNode_Name_ref_0(name),
                        optional_TNode_Object::new_TNode_String__ref_0(type_),
                        optional_TNode_Object::new_TNode_JSAny_0(AccessorAssembler_StoreICParameters::receiver(p)),
                    );
                } else {
                    ExitPoint::Return(exit_point, AccessorAssembler_StoreICParameters::value(p));
                }
            } else {
                CodeAssembler::CallRuntime_Object_TNode_Smi_1ad5(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    Runtime::kThrowTypeErrorIfStrict,
                    TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                    CodeAssembler::SmiConstant_MessageTemplate(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        message_template::kStrictReadOnlyProperty,
                    ),
                    name,
                    CodeStubAssembler::Typeof(
                        &raw mut (*this).base.base,
                        TNode_Object::new_JSAny(AccessorAssembler_StoreICParameters::receiver(p)),
                        optional_TNode_UintPtrT::new(),
                        optional_TNode_HeapObject::new(),
                    ),
                    AccessorAssembler_StoreICParameters::receiver(p),
                );
                ExitPoint::Return(exit_point, AccessorAssembler_StoreICParameters::value(p));
            }
        }
        if use_stub_cache as i32 == Self::kUseStubCache as i32 {
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut try_stub_cache);
            // Do megamorphic cache lookup only for Api objects where it definitely
            // pays off.
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode_IntegralT::new_BoolT(CodeStubAssembler::IsJSApiObjectInstanceType(
                    &raw mut (*this).base.base,
                    TNode_Int32T::new_Uint16T(instance_type),
                )),
                slow,
                goto_hint::kNone,
            );
            CodeAssembler::Comment(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"stub cache probe".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bf23f.p() }),
                ),
            );
            let mut var_handler = rt::room!(TypedCodeAssemblerVariable_MaybeObject);
            TypedCodeAssemblerVariable_MaybeObject::ctor(
                &raw mut var_handler,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_handler = rt::guard(&raw mut var_handler);
            let mut found_handler = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                &raw mut found_handler,
                &raw mut (*this).base.base.base_CodeAssembler,
                &raw mut var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _found_handler = rt::guard(&raw mut found_handler);
            let mut stub_cache_miss = rt::room!(CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                &raw mut stub_cache_miss,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _stub_cache_miss = rt::guard(&raw mut stub_cache_miss);
            AccessorAssembler::TryProbeStubCache(
                this as *mut AccessorAssembler,
                AccessorAssembler_StoreICParameters::stub_cache(
                    p,
                    CodeAssembler::isolate(&raw const (*this).base.base.base_CodeAssembler),
                ),
                TNode_JSAny::new_JSReceiver(receiver),
                receiver_map,
                name,
                &raw mut found_handler,
                &raw mut var_handler,
                &raw mut stub_cache_miss,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut found_handler);
            CodeAssembler::Comment(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"KeyedStoreGeneric found handler".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eda6d.p() }),
                ),
            );
            AccessorAssembler::HandleStoreICHandlerCase(
                this as *mut AccessorAssembler,
                p,
                TypedCodeAssemblerVariable_MaybeObject::value(&raw const var_handler),
                &raw mut stub_cache_miss,
                accessor_assembler_ic_mode::kNonGlobalIC,
                AccessorAssembler::kOnlyProperties,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut stub_cache_miss);
            CodeAssembler::Comment(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"KeyedStoreGeneric_miss".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f6b28.p() }),
                ),
            );
            CodeAssembler::TailCallRuntime_TNode_Object_e35a(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kKeyedStoreIC_Miss,
                TNode_Object::new_Context(AccessorAssembler_StoreICParameters::context(p)),
                AccessorAssembler_StoreICParameters::value(p),
                AccessorAssembler_StoreICParameters::slot(p),
                AccessorAssembler_StoreICParameters::vector(p),
                AccessorAssembler_StoreICParameters::receiver(p),
                name,
            );
        }
    }

    // Helper that is used by the public KeyedStoreGeneric and by StoreProperty.
    pub unsafe fn KeyedStoreGeneric_TNode_Context(
        this: *mut Self,
        context: TNode_Context,
        receiver_maybe_smi: TNode_JSAny,
        key: TNode_Object,
        value: TNode_Object,
        language_mode: Maybe_LanguageMode,
        use_stub_cache: KeyedStoreGenericAssembler_UseStubCache,
        slot: TNode_TaggedIndex,
        maybe_vector: TNode_HeapObject,
    ) {
        let mut var_index = rt::room!(TypedCodeAssemblerVariable_IntPtrT);
        TypedCodeAssemblerVariable_IntPtrT::ctor(&raw mut var_index, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_index = rt::guard(&raw mut var_index);
        let mut var_unique = rt::room!(TypedCodeAssemblerVariable_Name);
        TypedCodeAssemblerVariable_Name::ctor(&raw mut var_unique, &raw mut (*this).base.base.base_CodeAssembler);
        let _var_unique = rt::guard(&raw mut var_unique);
        let mut if_index = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            &raw mut if_index,
            &raw mut (*this).base.base.base_CodeAssembler,
            &raw mut var_index as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_index = rt::guard(&raw mut if_index);
        let mut if_unique_name = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut if_unique_name,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_unique_name = rt::guard(&raw mut if_unique_name);
        let mut not_internalized = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut not_internalized,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_internalized = rt::guard(&raw mut not_internalized);
        let mut slow = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut slow,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _slow = rt::guard(&raw mut slow);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode_MaybeObject::new_JSAny(receiver_maybe_smi),
            )),
            &raw mut slow,
            goto_hint::kNone,
        );
        let receiver =
            CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSAnyNotSmi_JSAnyNotSmi(&mut CodeAssembler::Cast_JSAny(
                &raw mut (*this).base.base.base_CodeAssembler,
                receiver_maybe_smi,
                rt::EMPTY.as_ptr(),
            ));
        let receiver_map =
            CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode_HeapObject::new_JSAnyNotSmi(receiver));
        let instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, receiver_map);
        // Receivers requiring non-standard element accesses (interceptors, access
        // checks, strings and string wrappers, proxies) are handled in the runtime.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsCustomElementsReceiverInstanceType(
                &raw mut (*this).base.base,
                TNode_Int32T::new_Uint16T(instance_type),
            )),
            &raw mut slow,
            goto_hint::kNone,
        );
        CodeStubAssembler::TryToName(
            &raw mut (*this).base.base,
            key,
            &raw mut if_index,
            &raw mut var_index,
            &raw mut if_unique_name,
            &raw mut var_unique,
            &raw mut slow,
            &raw mut not_internalized,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_index);
        CodeAssembler::Comment(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"integer index".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6644a.p() }),
            ),
        );
        Self::EmitGenericElementStore(
            this,
            CodeAssembler_CheckedNode_JSAnyNotSmi_1::to_TNode_JSObject_JSObject(&mut CodeAssembler::Cast_JSAnyNotSmi(
                &raw mut (*this).base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
            receiver_map,
            instance_type,
            TypedCodeAssemblerVariable_IntPtrT::value(&raw const var_index),
            value,
            context,
            &raw mut slow,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut if_unique_name);
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"key is unique name".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d7abe.p() }),
                ),
            );
            let p = AccessorAssembler::MakeStoreICParameters_TNode_JSAnyNotSmi(
                this as *mut AccessorAssembler,
                context,
                receiver,
                receiver_map,
                TNode_Object::new_Name(TypedCodeAssemblerVariable_Name::value(&raw const var_unique)),
                value,
                optional_TNode_Smi::new_nullopt_t(nullopt),
                slot,
                maybe_vector,
                accessor_assembler_store_ic_mode::kDefault,
            );
            let mut direct_exit = ExitPoint::new(&raw mut (*this).base.base);
            let _direct_exit = rt::guard(&raw mut direct_exit);
            Self::EmitGenericPropertyStore_ExitPoint_ptr(
                this,
                CodeAssembler_CheckedNode_JSAnyNotSmi_1::to_TNode_JSReceiver_JSReceiver(
                    &mut CodeAssembler::Cast_JSAnyNotSmi(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        receiver,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                receiver_map,
                instance_type,
                &raw const p,
                &raw mut direct_exit,
                &raw mut slow,
                language_mode,
                use_stub_cache,
            );
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut not_internalized);
        if FlagValues::internalize_on_the_fly.to_bool() {
            CodeStubAssembler::TryInternalizeString(
                &raw mut (*this).base.base,
                CodeAssembler_CheckedNode_Object_1::to_TNode_String__String_(&mut CodeAssembler::Cast_Object(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    key,
                    rt::EMPTY.as_ptr(),
                )),
                &raw mut if_index,
                &raw mut var_index,
                &raw mut if_unique_name,
                &raw mut var_unique,
                &raw mut slow,
                &raw mut slow,
            );
        } else {
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut slow);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut slow);
        if Self::IsSet(this) || Self::IsDefineNamedOwn(this) {
            CodeAssembler::Comment(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"KeyedStoreGeneric_slow".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_17293.p() }),
                ),
            );
            CodeAssembler::TailCallRuntime_4a57(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kSetKeyedProperty,
                TNode_Object::new_Context(context),
                receiver,
                key,
                value,
            );
        } else if Self::IsDefineKeyedOwn(this) {
            CodeAssembler::TailCallRuntime_4a57(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kDefineObjectOwnProperty,
                TNode_Object::new_Context(context),
                receiver,
                key,
                value,
            );
        } else {
            let flags = CodeAssembler::SmiConstant_d918(
                &raw mut (*this).base.base.base_CodeAssembler,
                define_keyed_own_property_in_literal_flag::kNoFlags,
            );
            let invalid_slot = CodeAssembler::TaggedIndexConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                FeedbackSlot::Invalid().ToInt() as isize,
            );
            CodeAssembler::TailCallRuntime_5ebe(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kDefineKeyedOwnPropertyInLiteral,
                TNode_Object::new_Context(context),
                receiver,
                key,
                value,
                flags,
                CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base),
                invalid_slot,
            );
        }
    }

    pub unsafe fn KeyedStoreGeneric(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base.base_CodeAssembler,
            StoreNoFeedbackDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8e505.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            StoreNoFeedbackDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2eabd.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            StoreNoFeedbackDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c7772.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base.base_CodeAssembler,
            StoreNoFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_13aca.p() }),
        );
        Self::KeyedStoreGeneric_TNode_Context(
            this,
            context,
            receiver,
            name,
            value,
            Nothing_LanguageMode(),
            Self::kDontUseStubCache,
            TNode_TaggedIndex::new(),
            TNode_HeapObject::new(),
        );
    }

    pub unsafe fn KeyedStoreMegamorphic(this: *mut Self) {
        let receiver = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base.base_CodeAssembler,
            StoreWithVectorDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dcbe2.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            StoreWithVectorDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c0281.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            StoreWithVectorDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_29b2d.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base.base_CodeAssembler,
            StoreWithVectorDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5dc89.p() }),
        );
        let slot = CodeAssembler::Parameter_TaggedIndex(
            &raw mut (*this).base.base.base_CodeAssembler,
            StoreWithVectorDescriptor::kSlot,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_447b3.p() }),
        );
        let maybe_vector = CodeAssembler::Parameter_HeapObject(
            &raw mut (*this).base.base.base_CodeAssembler,
            StoreWithVectorDescriptor::kVector,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_50e7d.p() }),
        );
        Self::KeyedStoreGeneric_TNode_Context(
            this,
            context,
            receiver,
            name,
            value,
            Nothing_LanguageMode(),
            Self::kUseStubCache,
            slot,
            maybe_vector,
        );
    }

    pub unsafe fn StoreProperty(
        this: *mut Self,
        context: TNode_Context,
        receiver: TNode_JSAny,
        key: TNode_Object,
        value: TNode_Object,
        language_mode: LanguageMode,
    ) {
        Self::KeyedStoreGeneric_TNode_Context(
            this,
            context,
            receiver,
            key,
            value,
            Just_LanguageMode(language_mode),
            Self::kDontUseStubCache,
            TNode_TaggedIndex::new(),
            TNode_HeapObject::new(),
        );
    }

    pub unsafe fn StoreIC_NoFeedback(this: *mut Self) {
        let receiver_maybe_smi = CodeAssembler::Parameter_JSAny(
            &raw mut (*this).base.base.base_CodeAssembler,
            StoreNoFeedbackDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_35830.p() }),
        );
        let name = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            StoreNoFeedbackDescriptor::kName,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eee19.p() }),
        );
        let value = CodeAssembler::Parameter_Object(
            &raw mut (*this).base.base.base_CodeAssembler,
            StoreNoFeedbackDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f810a.p() }),
        );
        let context = CodeAssembler::Parameter_Context(
            &raw mut (*this).base.base.base_CodeAssembler,
            StoreNoFeedbackDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8d9dd.p() }),
        );
        let mut miss = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut miss,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _miss = rt::guard(&raw mut miss);
        let mut store_property = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut store_property,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _store_property = rt::guard(&raw mut store_property);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode_MaybeObject::new_JSAny(receiver_maybe_smi),
            )),
            &raw mut miss,
            goto_hint::kNone,
        );
        let receiver =
            CodeAssembler_CheckedNode_JSAny_1::to_TNode_JSAnyNotSmi_JSAnyNotSmi(&mut CodeAssembler::Cast_JSAny(
                &raw mut (*this).base.base.base_CodeAssembler,
                receiver_maybe_smi,
                rt::EMPTY.as_ptr(),
            ));
        let receiver_map =
            CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode_HeapObject::new_JSAnyNotSmi(receiver));
        let instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, receiver_map);
        // Receivers requiring non-standard element accesses (interceptors, access
        // checks, strings and string wrappers, proxies) are handled in the runtime.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(CodeStubAssembler::IsSpecialReceiverInstanceType(
                &raw mut (*this).base.base,
                TNode_Int32T::new_Uint16T(instance_type),
            )),
            &raw mut miss,
            goto_hint::kNone,
        );
        // Using KeyedStoreGenericAssembler for named stores is a hack (see
        // DefineNamedOwnICNoFeedbackGenerator::Generate). For the "no feedback"
        // case, using kDefineNamedOwn is fine below.
        let p = AccessorAssembler::MakeStoreICParameters_TNode_JSAnyNotSmi(
            this as *mut AccessorAssembler,
            context,
            receiver,
            receiver_map,
            name,
            value,
            optional_TNode_Smi::new_nullopt_t(nullopt),
            TNode_TaggedIndex::new(),
            TNode_HeapObject::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
            if Self::IsDefineNamedOwn(this) {
                accessor_assembler_store_ic_mode::kDefineNamedOwn
            } else {
                accessor_assembler_store_ic_mode::kDefault
            },
        );
        Self::EmitGenericPropertyStore(
            this,
            CodeAssembler_CheckedNode_JSAnyNotSmi_1::to_TNode_JSReceiver_JSReceiver(
                &mut CodeAssembler::Cast_JSAnyNotSmi(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            receiver_map,
            instance_type,
            &raw const p,
            &raw mut miss,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut miss);
        let runtime: Runtime_FunctionId =
            if Self::IsDefineNamedOwn(this) { Runtime::kDefineNamedOwnIC_Miss } else { Runtime::kStoreIC_Miss };
        let slot = CodeAssembler::TaggedIndexConstant(
            &raw mut (*this).base.base.base_CodeAssembler,
            FeedbackSlot::Invalid().ToInt() as isize,
        );
        CodeAssembler::TailCallRuntime_TNode_Object_d475(
            &raw mut (*this).base.base.base_CodeAssembler,
            runtime,
            TNode_Object::new_Context(context),
            value,
            slot,
            CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base),
            receiver_maybe_smi,
            name,
        );
    }

    pub unsafe fn StoreProperty_TNode_JSReceiver(
        this: *mut Self,
        context: TNode_Context,
        receiver: TNode_JSReceiver,
        is_simple_receiver: TNode_BoolT,
        unique_name: TNode_Name,
        value: TNode_Object,
        language_mode: LanguageMode,
    ) {
        let receiver_map =
            CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode_HeapObject::new_JSReceiver(receiver));
        let p = AccessorAssembler::MakeStoreICParameters_TNode_JSAnyNotSmi(
            this as *mut AccessorAssembler,
            context,
            TNode_JSAnyNotSmi::new_JSReceiver(receiver),
            receiver_map,
            TNode_Object::new_Name(unique_name),
            value,
            optional_TNode_Smi::new_nullopt_t(nullopt),
            TNode_TaggedIndex::new(),
            TNode_HeapObject::new_ReadOnly_Undefined(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base)),
            accessor_assembler_store_ic_mode::kDefault,
        );
        let mut done = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(&raw mut done);
        let mut slow = rt::room!(CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            &raw mut slow,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _slow = rt::guard(&raw mut slow);
        let mut exit_point: ExitPoint = {
            rt::large_temp!(t_1, __Cr_function_fn_b4b16);
            __Cr_function_fn_b4b16::__Cr_ctor_Lambda_void_Lambda_647_a2895(
                t_1.p(),
                KeyedStoreGenericAssembler_StoreProperty_Lambda { this_: this, done: &raw mut done },
            );
            ExitPoint::new_function_fn_ref(&raw mut (*this).base.base, t_1.live())
        };
        let _exit_point = rt::guard(&raw mut exit_point);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode_IntegralT::new_BoolT(is_simple_receiver),
            &raw mut slow,
            goto_hint::kNone,
        );
        let instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, receiver_map);
        Self::EmitGenericPropertyStore_ExitPoint_ptr(
            this,
            receiver,
            receiver_map,
            instance_type,
            &raw const p,
            &raw mut exit_point,
            &raw mut slow,
            Just_LanguageMode(language_mode),
            Self::kDontUseStubCache,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut slow);
        if Self::IsDefineKeyedOwnInLiteral(this) {
            let flags = CodeAssembler::SmiConstant_d918(
                &raw mut (*this).base.base.base_CodeAssembler,
                define_keyed_own_property_in_literal_flag::kNoFlags,
            );
            let slot = CodeAssembler::TaggedIndexConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                FeedbackSlot::Invalid().ToInt() as isize,
            );
            CodeAssembler::CallRuntime_Object_d691(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kDefineKeyedOwnPropertyInLiteral,
                TNode_Object::new_Context(context),
                receiver,
                unique_name,
                value,
                flags,
                AccessorAssembler_StoreICParameters::vector(&raw const p),
                slot,
            );
        } else {
            CodeAssembler::CallRuntime_Object_7915(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kSetKeyedProperty,
                TNode_Object::new_Context(context),
                receiver,
                unique_name,
                value,
            );
        }
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, &raw mut done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, &raw mut done);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreGenericAssembler_StoreProperty_Lambda {
    pub this_: *mut KeyedStoreGenericAssembler,
    pub done: *mut CodeAssemblerLabel,
}

impl KeyedStoreGenericAssembler_StoreProperty_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, result: TNode_Object) {
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base.base_CodeAssembler, (*this).done);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreMegamorphicGenerator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreGenericGenerator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefineKeyedOwnGenericGenerator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreICNoFeedbackGenerator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefineNamedOwnICNoFeedbackGenerator {
    pub _empty: u8,
}
