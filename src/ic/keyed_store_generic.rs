// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/keyed-store-generic.cc, src/ic/keyed-store-generic.h

use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_maybe::{Maybe, v8_Just_T_140_d378b, v8_Nothing_135_9b137};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_b4b16;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BitField_bool_21_1, BitField_bool_27_1};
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
    PhiMachineRepresentationOf_HeapObject, PhiMachineRepresentationOf_IntPtrT, PhiMachineRepresentationOf_Map,
    PhiMachineRepresentationOf_MaybeObject, PhiMachineRepresentationOf_Name,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::interface_descriptors::{StoreNoFeedbackDescriptor, StoreWithVectorDescriptor};
use crate::src::codegen::machine_type::{MachineType, machine_representation};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, PhiMachineRepresentationOf_Object, TNode, Uint16T, Uint32T, UintPtrT, Word32T,
    WordT, internal_MachineRepresentationOf_01265,
};
use crate::src::common::globals::{
    LanguageMode, branch_hint, define_keyed_own_property_in_literal_flag, goto_hint, kInt32Size, kTaggedSize,
    kUndefinedNanInt64, kUndefinedNanLower32, kUndefinedNanUpper32, language_mode,
};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable, CodeAssembler_CheckedNode,
    CodeAssembler_MessageWithSourceLocation, TypedCodeAssemblerVariable,
};
use crate::src::flags::flags::FlagValues;
use crate::src::ic::accessor_assembler::{
    AccessorAssembler, AccessorAssembler_StoreICParameters, ExitPoint, accessor_assembler_ic_mode,
    accessor_assembler_store_ic_mode,
};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::dictionary::{BaseNameDictionary, GlobalDictionary, GlobalDictionaryShape, NameDictionary};
use crate::src::objects::elements_kind::{
    DICTIONARY_ELEMENTS, ElementsKind, FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND, GetHoleyElementsKind,
    HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, HOLEY_SMI_ELEMENTS, LAST_ELEMENTS_KIND,
    LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND, NO_ELEMENTS, PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS,
    PACKED_SMI_ELEMENTS,
};
use crate::src::objects::fixed_array::WeakFixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{NONE, PropertyDetails, property_kind};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::union::{JSAny, JSAnyNotSmi, MaybeObject, Union_Smi_Object_aab6, internal_Union_e13b5};
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};
use crate::src::utils::utils::FeedbackSlot;
use rt::offset_of;

pub type StoreMode = i32;
pub mod store_mode {
    /// kSet implements [[Set]] in the spec and traverses the prototype
    /// chain to invoke setters. it's used by KeyedStoreIC and StoreIC to
    /// set the properties when there is no feedback.
    pub const kSet: i32 = 0;
    /// kDefineKeyedOwnInLiteral implements [[CreateDataProperty]] in the spec,
    /// and it assumes that the receiver is a JSObject that is created by us.
    /// It is used by Object.fromEntries(), CloneObjectIC and
    /// StoreInArrayLiteralIC to define a property in an object without
    /// traversing the prototype chain.
    /// TODO(v8:12548): merge this into the more generic kDefineKeyedOwn.
    pub const kDefineKeyedOwnInLiteral: i32 = 1;
    /// kDefineNamedOwn implements [[CreateDataProperty]] but it can deal with
    /// user-defined receivers such as a JSProxy. It also assumes that the key
    /// is statically known. It's used to initialize named roperties in object
    /// literals and named public class fields.
    pub const kDefineNamedOwn: i32 = 2;
    /// kDefineKeyedOwn implements [[CreateDataProperty]], but it can deal with
    /// user-defined receivers such as a JSProxy, and for private class fields,
    /// it will throw if the field does already exist. It's different from
    /// kDefineNamedOwn in that it does not assume the key is statically known.
    /// It's used to initialized computed public class fields and private
    /// class fields.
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
        receiver: TNode<JSReceiver>,
        receiver_map: TNode<Map>,
        instance_type: TNode<Uint16T>,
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
            v8_Nothing_135_9b137(),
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
    pub unsafe fn ShouldCheckPrototypeValidity(this: *const Self) -> bool {
        // We don't do this for "in-literal" stores, because it is impossible for
        // the target object to be a "prototype".
        // We don't need the prototype validity check for "own" stores, because
        // we don't care about the prototype chain.
        // Thus, we need the prototype check only for ordinary stores.
        Self::IsSet(this)
    }
}

impl KeyedStoreMegamorphicGenerator {
    pub unsafe fn Generate(state: *mut CodeAssemblerState) {
        rt::local!(assembler, KeyedStoreGenericAssembler);
        KeyedStoreGenericAssembler::ctor(assembler, state, store_mode::kSet);
        let _assembler = rt::guard(assembler);
        KeyedStoreGenericAssembler::KeyedStoreMegamorphic(assembler);
    }
}

impl KeyedStoreGenericGenerator {
    pub unsafe fn Generate(state: *mut CodeAssemblerState) {
        rt::local!(assembler, KeyedStoreGenericAssembler);
        KeyedStoreGenericAssembler::ctor(assembler, state, store_mode::kSet);
        let _assembler = rt::guard(assembler);
        KeyedStoreGenericAssembler::KeyedStoreGeneric(assembler);
    }
}

impl DefineKeyedOwnGenericGenerator {
    pub unsafe fn Generate(state: *mut CodeAssemblerState) {
        rt::local!(assembler, KeyedStoreGenericAssembler);
        KeyedStoreGenericAssembler::ctor(assembler, state, store_mode::kDefineKeyedOwn);
        let _assembler = rt::guard(assembler);
        KeyedStoreGenericAssembler::KeyedStoreGeneric(assembler);
    }
}

impl StoreICNoFeedbackGenerator {
    pub unsafe fn Generate(state: *mut CodeAssemblerState) {
        rt::local!(assembler, KeyedStoreGenericAssembler);
        KeyedStoreGenericAssembler::ctor(assembler, state, store_mode::kSet);
        let _assembler = rt::guard(assembler);
        KeyedStoreGenericAssembler::StoreIC_NoFeedback(assembler);
    }
}

impl DefineNamedOwnICNoFeedbackGenerator {
    pub unsafe fn Generate(state: *mut CodeAssemblerState) {
        // TODO(v8:12548): it's a hack to reuse KeyedStoreGenericAssembler for
        // DefineNamedOwnIC, we should separate it out.
        rt::local!(assembler, KeyedStoreGenericAssembler);
        KeyedStoreGenericAssembler::ctor(assembler, state, store_mode::kDefineNamedOwn);
        let _assembler = rt::guard(assembler);
        KeyedStoreGenericAssembler::StoreIC_NoFeedback(assembler);
    }
}

impl KeyedStoreGenericGenerator {
    /// Building block for fast path of Object.assign implementation.
    pub unsafe fn SetProperty_TNode_JSReceiver(
        state: *mut CodeAssemblerState,
        context: TNode<Context>,
        receiver: TNode<JSReceiver>,
        is_simple_receiver: TNode<BoolT>,
        name: TNode<Name>,
        value: TNode<Object>,
        language_mode: LanguageMode,
    ) {
        rt::local!(assembler, KeyedStoreGenericAssembler);
        KeyedStoreGenericAssembler::ctor(assembler, state, store_mode::kSet);
        let _assembler = rt::guard(assembler);
        KeyedStoreGenericAssembler::StoreProperty_TNode_JSReceiver(
            assembler,
            context,
            receiver,
            is_simple_receiver,
            name,
            value,
            language_mode,
        );
    }

    /// Same as above but more generic. I.e. the receiver can by anything and the
    /// key does not have to be unique. Essentially the same as KeyedStoreGeneric.
    pub unsafe fn SetProperty(
        state: *mut CodeAssemblerState,
        context: TNode<Context>,
        receiver: TNode<JSAny>,
        key: TNode<Object>,
        value: TNode<Object>,
        language_mode: LanguageMode,
    ) {
        rt::local!(assembler, KeyedStoreGenericAssembler);
        KeyedStoreGenericAssembler::ctor(assembler, state, store_mode::kSet);
        let _assembler = rt::guard(assembler);
        KeyedStoreGenericAssembler::StoreProperty(assembler, context, receiver, key, value, language_mode);
    }

    pub unsafe fn CreateDataProperty(
        state: *mut CodeAssemblerState,
        context: TNode<Context>,
        receiver: TNode<JSObject>,
        key: TNode<Object>,
        value: TNode<Object>,
    ) {
        rt::local!(assembler, KeyedStoreGenericAssembler);
        KeyedStoreGenericAssembler::ctor(assembler, state, store_mode::kDefineKeyedOwnInLiteral);
        let _assembler = rt::guard(assembler);
        KeyedStoreGenericAssembler::StoreProperty(
            assembler,
            context,
            TNode::<JSAny>::new_T::<JSObject>(receiver),
            key,
            value,
            language_mode::kStrict,
        );
    }
}

impl KeyedStoreGenericAssembler {
    pub unsafe fn BranchIfPrototypesMayHaveReadOnlyElements(
        this: *mut Self,
        receiver_map: TNode<Map>,
        maybe_read_only_elements: *mut CodeAssemblerLabel,
        only_fast_writable_elements: *mut CodeAssemblerLabel,
    ) {
        rt::local!(var_map, TypedCodeAssemblerVariable<Map>);
        TypedCodeAssemblerVariable::<Map>::ctor::<{ PhiMachineRepresentationOf_Map }>(
            var_map,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_map = rt::guard(var_map);
        TypedCodeAssemblerVariable::<Map>::op_assign(var_map, receiver_map);
        rt::local!(loop_body, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            loop_body,
            &raw mut (*this).base.base.base_CodeAssembler,
            var_map as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop_body = rt::guard(loop_body);
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_body);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, loop_body);
        let map = TypedCodeAssemblerVariable::<Map>::value(var_map);
        let prototype = TNode::<HeapObject>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(
            CodeStubAssembler::LoadMapPrototype(&raw mut (*this).base.base, map),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNull(
                &raw mut (*this).base.base,
                TNode::<Object>::new_T::<HeapObject>(prototype),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1480c.p() }),
            )),
            only_fast_writable_elements,
            goto_hint::kNone,
        );
        let prototype_map = CodeStubAssembler::LoadMap(&raw mut (*this).base.base, prototype);
        TypedCodeAssemblerVariable::<Map>::op_assign(var_map, prototype_map);
        let instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, prototype_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCustomElementsReceiverInstanceType(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint16T>(instance_type),
            )),
            maybe_read_only_elements,
            goto_hint::kNone,
        );
        let elements_kind = CodeStubAssembler::LoadMapElementsKind(&raw mut (*this).base.base, prototype_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsFastOrNonExtensibleOrSealedElementsKind(
                &raw mut (*this).base.base,
                elements_kind,
            )),
            loop_body,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(elements_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    NO_ELEMENTS as i32,
                )),
            )),
            loop_body,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, maybe_read_only_elements);
    }

    pub unsafe fn TryRewriteElements(
        this: *mut Self,
        receiver: TNode<JSObject>,
        receiver_map: TNode<Map>,
        elements: TNode<FixedArrayBase>,
        native_context: TNode<NativeContext>,
        from_kind: ElementsKind,
        to_kind: ElementsKind,
        bailout: *mut CodeAssemblerLabel,
    ) {
        let holey_from_kind = GetHoleyElementsKind(from_kind);
        let holey_to_kind = GetHoleyElementsKind(to_kind);
        if AllocationSite::ShouldTrack_ElementsKind(from_kind, to_kind) {
            CodeStubAssembler::TrapAllocationSiteInCache(&raw mut (*this).base.base, receiver, bailout);
        }
        rt::local!(perform_transition, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            perform_transition,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _perform_transition = rt::guard(perform_transition);
        rt::local!(check_holey_map, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            check_holey_map,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _check_holey_map = rt::guard(check_holey_map);
        rt::local!(var_target_map, TypedCodeAssemblerVariable<Map>);
        TypedCodeAssemblerVariable::<Map>::ctor::<{ PhiMachineRepresentationOf_Map }>(
            var_target_map,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_target_map = rt::guard(var_target_map);
        // Check if the receiver has the default |from_kind| map.
        let packed_map =
            CodeStubAssembler::LoadJSArrayElementsMap(&raw mut (*this).base.base, from_kind, native_context);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedNotEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(receiver_map),
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(packed_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_07474.p() }),
            )),
            check_holey_map,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<Map>::op_assign(
            var_target_map,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    Context::ArrayMapIndex(to_kind),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, perform_transition);
        // Check if the receiver has the default |holey_from_kind| map.
        CodeStubAssembler::Bind(&raw mut (*this).base.base, check_holey_map);
        let holey_map = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode::<Context>::new_T::<NativeContext>(native_context),
            Context::ArrayMapIndex(holey_from_kind),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedNotEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(receiver_map),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(holey_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_64988.p() }),
            )),
            bailout,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<Map>::op_assign(
            var_target_map,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    Context::ArrayMapIndex(holey_to_kind),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, perform_transition);
        // Found a supported transition target map, perform the transition!
        CodeStubAssembler::Bind(&raw mut (*this).base.base, perform_transition);
        if CodeStubAssembler::IsDoubleElementsKind(&raw mut (*this).base.base, from_kind)
            != CodeStubAssembler::IsDoubleElementsKind(&raw mut (*this).base.base, to_kind)
        {
            let capacity = CodeStubAssembler::LoadFixedArrayBaseLength(&raw mut (*this).base.base, elements);
            CodeStubAssembler::GrowElementsCapacity_IntPtrT(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::new_T::<JSObject>(receiver),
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
            TNode::<HeapObject>::new_T::<JSObject>(receiver),
            TypedCodeAssemblerVariable::<Map>::value(var_target_map),
        );
    }

    pub unsafe fn TryChangeToHoleyMapHelper(
        this: *mut Self,
        receiver: TNode<JSObject>,
        receiver_map: TNode<Map>,
        native_context: TNode<NativeContext>,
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
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedNotEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(receiver_map),
                TNode::<Union_Smi_Object_aab6>::new_T::<Map>(packed_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_04a8b.p() }),
            )),
            map_mismatch,
            goto_hint::kNone,
        );
        if AllocationSite::ShouldTrack_ElementsKind(packed_kind, holey_kind) {
            CodeStubAssembler::TrapAllocationSiteInCache(&raw mut (*this).base.base, receiver, bailout);
        }
        let holey_map = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                TNode::<Context>::new_T::<NativeContext>(native_context),
                Context::ArrayMapIndex(holey_kind),
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeStubAssembler::StoreMap(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<JSObject>(receiver),
            holey_map,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
    }

    pub unsafe fn TryChangeToHoleyMap(
        this: *mut Self,
        receiver: TNode<JSObject>,
        receiver_map: TNode<Map>,
        current_elements_kind: TNode<Word32T>,
        context: TNode<Context>,
        packed_kind: ElementsKind,
        bailout: *mut CodeAssemblerLabel,
    ) {
        let holey_kind = GetHoleyElementsKind(packed_kind);
        rt::local!(already_holey, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            already_holey,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _already_holey = rt::guard(already_holey);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                current_elements_kind,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    holey_kind as i32,
                )),
            )),
            already_holey,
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
            already_holey,
            bailout,
            bailout,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, already_holey);
    }

    pub unsafe fn TryChangeToHoleyMapMulti(
        this: *mut Self,
        receiver: TNode<JSObject>,
        receiver_map: TNode<Map>,
        current_elements_kind: TNode<Word32T>,
        context: TNode<Context>,
        packed_kind: ElementsKind,
        packed_kind_2: ElementsKind,
        bailout: *mut CodeAssemblerLabel,
    ) {
        let holey_kind = GetHoleyElementsKind(packed_kind);
        let holey_kind_2 = GetHoleyElementsKind(packed_kind_2);
        rt::local!(already_holey, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            already_holey,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _already_holey = rt::guard(already_holey);
        rt::local!(check_other_kind, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            check_other_kind,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _check_other_kind = rt::guard(check_other_kind);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                current_elements_kind,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    holey_kind as i32,
                )),
            )),
            already_holey,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                current_elements_kind,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    holey_kind_2 as i32,
                )),
            )),
            already_holey,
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
            already_holey,
            check_other_kind,
            bailout,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, check_other_kind);
        Self::TryChangeToHoleyMapHelper(
            this,
            receiver,
            receiver_map,
            native_context,
            packed_kind_2,
            holey_kind_2,
            already_holey,
            bailout,
            bailout,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, already_holey);
    }

    pub unsafe fn MaybeUpdateLengthAndReturn(
        this: *mut Self,
        receiver: TNode<JSObject>,
        index: TNode<IntPtrT>,
        value: TNode<Object>,
        update_length: KeyedStoreGenericAssembler_UpdateLength,
    ) {
        if update_length != Self::kDontChangeLength {
            let new_length = CodeStubAssembler::SmiTag(
                &raw mut (*this).base.base,
                CodeAssembler::Signed(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        index,
                        CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
                    )),
                ),
            );
            CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
                Smi,
                { internal_MachineRepresentationOf_01265::<Smi>::value },
            >(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::new_T::<JSObject>(receiver),
                offset_of!(JSArray, length_) as i32,
                new_length,
            );
        }
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base_CodeAssembler, value);
    }

    pub unsafe fn StoreElementWithCapacity(
        this: *mut Self,
        receiver: TNode<JSObject>,
        receiver_map: TNode<Map>,
        elements: TNode<FixedArrayBase>,
        elements_kind: TNode<Word32T>,
        index: TNode<IntPtrT>,
        value: TNode<Object>,
        context: TNode<Context>,
        slow: *mut CodeAssemblerLabel,
        update_length: KeyedStoreGenericAssembler_UpdateLength,
    ) {
        if update_length != Self::kDontChangeLength {
            // Check if the length property is writable. The fast check is only
            // supported for fast properties.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsDictionaryMap(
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
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord32(
                    &raw mut (*this).base.base,
                    TNode::<Word32T>::new_T::<Uint32T>(details),
                    PropertyDetails::kAttributesReadOnlyMask as u32,
                )),
                slow,
                goto_hint::kNone,
            );
        }
        let kHeaderSize: i32 = 7;
        rt::local!(check_double_elements, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            check_double_elements,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _check_double_elements = rt::guard(check_double_elements);
        rt::local!(check_cow_elements, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            check_cow_elements,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _check_cow_elements = rt::guard(check_cow_elements);
        let elements_map = CodeStubAssembler::LoadMap(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<FixedArrayBase>(elements),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNotFixedArrayMap(
                &raw mut (*this).base.base,
                TNode::<Object>::new_T::<Map>(elements_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_005a1.p() }),
            )),
            check_double_elements,
            goto_hint::kNone,
        );
        // FixedArray backing store -> Smi or object elements.
        let offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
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
                rt::local!(hole_check_passed, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    hole_check_passed,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _hole_check_passed = rt::guard(hole_check_passed);
                if update_length == Self::kDontChangeLength {
                    let element =
                        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_Object(&mut CodeAssembler::Cast(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            CodeAssembler::Load_MachineType_Node_ptr_Node_ptr(
                                &raw mut (*this).base.base.base_CodeAssembler,
                                MachineType::AnyTagged(),
                                elements.to_Node_ptr(),
                                offset.to_Node_ptr(),
                            ),
                            rt::EMPTY.as_ptr(),
                        ));
                    CodeAssembler::GotoIf(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNotTheHole(
                            &raw mut (*this).base.base,
                            element,
                            SourceLocation::Current(source_location {
                                __ptr_: __Cr_source_location___impl_value_39759.p(),
                            }),
                        )),
                        hole_check_passed,
                        goto_hint::kNone,
                    );
                }
                Self::BranchIfPrototypesMayHaveReadOnlyElements(this, receiver_map, slow, hole_check_passed);
                CodeStubAssembler::Bind(&raw mut (*this).base.base, hole_check_passed);
            }
        }
        // Check if the value we're storing matches the elements_kind. Smis
        // can always be stored.
        {
            rt::local!(non_smi_value, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                non_smi_value,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _non_smi_value = rt::guard(non_smi_value);
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode::<MaybeObject>::new_T::<Object>(value),
                )),
                non_smi_value,
                goto_hint::kNone,
            );
            // If we're about to introduce holes, ensure holey elements.
            if update_length == Self::kBumpLengthWithGap {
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
            CodeStubAssembler::Bind(&raw mut (*this).base.base, non_smi_value);
        }
        // Check if we already have object elements; just do the store if so.
        {
            rt::local!(must_transition, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                must_transition,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _must_transition = rt::guard(must_transition);
            const { assert!(PACKED_SMI_ELEMENTS as i32 == 0) };
            const { assert!(HOLEY_SMI_ELEMENTS as i32 == 1) };
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32LessThanOrEqual(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    elements_kind,
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        HOLEY_SMI_ELEMENTS as i32,
                    )),
                )),
                must_transition,
                goto_hint::kNone,
            );
            if update_length == Self::kBumpLengthWithGap {
                Self::TryChangeToHoleyMap(this, receiver, receiver_map, elements_kind, context, PACKED_ELEMENTS, slow);
            }
            CodeAssembler::Store_Node_ptr(
                &raw mut (*this).base.base.base_CodeAssembler,
                elements.to_Node_ptr(),
                offset.to_Node_ptr(),
                value.to_Node_ptr(),
            );
            Self::MaybeUpdateLengthAndReturn(this, receiver, index, value, update_length);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, must_transition);
        }
        // Transition to the required ElementsKind.
        {
            rt::local!(transition_to_double, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                transition_to_double,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _transition_to_double = rt::guard(transition_to_double);
            rt::local!(transition_to_object, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                transition_to_object,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _transition_to_object = rt::guard(transition_to_object);
            let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            value,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                )),
                transition_to_double,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                    &raw mut (*this).base.base,
                    value,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b694d.p() }),
                )),
                transition_to_object,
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
            let double_offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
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
                const { assert!(kUndefinedNanLower32 == kUndefinedNanUpper32) };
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
            CodeStubAssembler::Bind(&raw mut (*this).base.base, transition_to_double);
            // If we're adding holes at the end, always transition to a holey
            // elements kind, otherwise try to remain packed.
            let target_kind: ElementsKind =
                if update_length == Self::kBumpLengthWithGap { HOLEY_DOUBLE_ELEMENTS } else { PACKED_DOUBLE_ELEMENTS };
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
            let double_offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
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
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(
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
            CodeStubAssembler::Bind(&raw mut (*this).base.base, transition_to_object);
            // If we're adding holes at the end, always transition to a holey
            // elements kind, otherwise try to remain packed.
            let target_kind: ElementsKind =
                if update_length == Self::kBumpLengthWithGap { HOLEY_ELEMENTS } else { PACKED_ELEMENTS };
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
            // The elements backing store didn't change, no reload necessary.
            CodeAssembler::Store_Node_ptr(
                &raw mut (*this).base.base.base_CodeAssembler,
                elements.to_Node_ptr(),
                offset.to_Node_ptr(),
                value.to_Node_ptr(),
            );
            Self::MaybeUpdateLengthAndReturn(this, receiver, index, value, update_length);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, check_double_elements);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNotFixedDoubleArrayMap(
                &raw mut (*this).base.base,
                TNode::<Object>::new_T::<Map>(elements_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a67e3.p() }),
            )),
            check_cow_elements,
            goto_hint::kNone,
        );
        // FixedDoubleArray backing store -> double elements.
        let offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
            &raw mut (*this).base.base,
            index,
            PACKED_DOUBLE_ELEMENTS,
            kHeaderSize,
        );
        if !Self::IsDefineKeyedOwnInLiteral(this) {
            // Check if we're about to overwrite the hole. We can safely do that
            // only if there can be no setters on the prototype chain.
            {
                rt::local!(hole_check_passed, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    hole_check_passed,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _hole_check_passed_2 = rt::guard(hole_check_passed);
                // If we know that we're storing beyond the previous array length, we
                // can skip the hole check (and always assume the hole).
                if update_length == Self::kDontChangeLength {
                    rt::local!(found_hole, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        found_hole,
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _found_hole = rt::guard(found_hole);
                    CodeStubAssembler::LoadDoubleWithUndefinedAndHoleCheck(
                        &raw mut (*this).base.base,
                        TNode::<Object>::new_T::<FixedArrayBase>(elements),
                        offset,
                        hole_check_passed,
                        found_hole,
                        MachineType::None_(),
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, hole_check_passed);
                    CodeStubAssembler::Bind(&raw mut (*this).base.base, found_hole);
                }
                Self::BranchIfPrototypesMayHaveReadOnlyElements(this, receiver_map, slow, hole_check_passed);
                CodeStubAssembler::Bind(&raw mut (*this).base.base, hole_check_passed);
            }
        }
        // Try to store the value as a double.
        {
            rt::local!(non_number_value, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                non_number_value,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _non_number_value = rt::guard(non_number_value);
            rt::local!(undefined_value, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                undefined_value,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _undefined_value = rt::guard(undefined_value);
            // V8_ENABLE_UNDEFINED_DOUBLE
            let mut double_value = CodeStubAssembler::TryTaggedToFloat64(
                &raw mut (*this).base.base,
                value,
                undefined_value,
                non_number_value,
            );
            // Make sure we do not store signalling NaNs into double arrays.
            double_value =
                CodeAssembler::Float64SilenceNaN(&raw mut (*this).base.base.base_CodeAssembler, double_value);
            // If we're about to introduce holes, ensure holey elements.
            if update_length == Self::kBumpLengthWithGap {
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
            // Convert undefined to double value.

            CodeStubAssembler::Bind(&raw mut (*this).base.base, undefined_value);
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
                const { assert!(kUndefinedNanLower32 == kUndefinedNanUpper32) };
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
            CodeStubAssembler::Bind(&raw mut (*this).base.base, non_number_value);
        }
        // Transition to object elements.
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let target_kind: ElementsKind =
            if update_length == Self::kBumpLengthWithGap { HOLEY_ELEMENTS } else { PACKED_ELEMENTS };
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
        let fast_offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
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
        CodeStubAssembler::Bind(&raw mut (*this).base.base, check_cow_elements);
        // TODO(jkummerow): Use GrowElementsCapacity instead of bailing out.
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, slow);
    }

    pub unsafe fn EmitGenericElementStore(
        this: *mut Self,
        receiver: TNode<JSObject>,
        receiver_map: TNode<Map>,
        instance_type: TNode<Uint16T>,
        index: TNode<IntPtrT>,
        value: TNode<Object>,
        context: TNode<Context>,
        slow: *mut CodeAssemblerLabel,
    ) {
        rt::local!(if_fast, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_fast,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast = rt::guard(if_fast);
        rt::local!(if_in_bounds, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_in_bounds,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_in_bounds = rt::guard(if_in_bounds);
        rt::local!(if_increment_length_by_one, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_increment_length_by_one,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_increment_length_by_one = rt::guard(if_increment_length_by_one);
        rt::local!(if_bump_length_with_gap, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_bump_length_with_gap,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_bump_length_with_gap = rt::guard(if_bump_length_with_gap);
        rt::local!(if_grow, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_grow,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_grow = rt::guard(if_grow);
        rt::local!(if_nonfast, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_nonfast,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_nonfast = rt::guard(if_nonfast);
        rt::local!(if_typed_array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_typed_array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_typed_array = rt::guard(if_typed_array);
        rt::local!(if_dictionary, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_dictionary,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_dictionary = rt::guard(if_dictionary);
        let elements = CodeStubAssembler::LoadElements(&raw mut (*this).base.base, receiver);
        let elements_kind = CodeStubAssembler::LoadMapElementsKind(&raw mut (*this).base.base, receiver_map);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsFastElementsKind_TNode_Int32T(
                &raw mut (*this).base.base,
                elements_kind,
            )),
            if_fast,
            if_nonfast,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_fast);
        rt::local!(if_array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_array = rt::guard(if_array);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSArrayInstanceType(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint16T>(instance_type),
            )),
            if_array,
            goto_hint::kNone,
        );
        let capacity = CodeStubAssembler::LoadFixedArrayBaseLength(&raw mut (*this).base.base, elements);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(index),
                TNode::<WordT>::new_T::<IntPtrT>(capacity),
            )),
            if_in_bounds,
            if_grow,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_array);
        let length = CodeStubAssembler::PositiveSmiUntag(
            &raw mut (*this).base.base,
            CodeStubAssembler::LoadFastJSArrayLength(
                &raw mut (*this).base.base,
                <CodeAssembler_CheckedNode<JSObject, true>>::to_TNode_JSArray(&mut CodeAssembler::Cast_T::<JSObject>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrLessThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(index),
                TNode::<WordT>::new_T::<IntPtrT>(length),
            )),
            if_in_bounds,
            goto_hint::kNone,
        );
        let capacity = CodeStubAssembler::LoadFixedArrayBaseLength(&raw mut (*this).base.base, elements);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::UintPtrGreaterThanOrEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(index),
                TNode::<WordT>::new_T::<IntPtrT>(capacity),
            )),
            if_grow,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::WordEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(index),
                TNode::<WordT>::new_T::<IntPtrT>(length),
            )),
            if_increment_length_by_one,
            if_bump_length_with_gap,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_in_bounds);
        Self::StoreElementWithCapacity(
            this,
            receiver,
            receiver_map,
            elements,
            TNode::<Word32T>::new_T::<Int32T>(elements_kind),
            index,
            value,
            context,
            slow,
            Self::kDontChangeLength,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_increment_length_by_one);
        Self::StoreElementWithCapacity(
            this,
            receiver,
            receiver_map,
            elements,
            TNode::<Word32T>::new_T::<Int32T>(elements_kind),
            index,
            value,
            context,
            slow,
            Self::kIncrementLengthByOne,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_bump_length_with_gap);
        Self::StoreElementWithCapacity(
            this,
            receiver,
            receiver_map,
            elements,
            TNode::<Word32T>::new_T::<Int32T>(elements_kind),
            index,
            value,
            context,
            slow,
            Self::kBumpLengthWithGap,
        );
        // Out-of-capacity accesses (index >= capacity) jump here. Additionally,
        // an ElementsKind transition might be necessary.
        // The index can also be negative or larger than kMaxElementIndex at this
        // point! Jump to the runtime in that case to convert it to a named property.
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_grow);
        CodeAssembler::Comment(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Grow backing store".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bc3bb.p() }),
            ),
        );
        // TODO(jkummerow): Support inline backing store growth.
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, slow);
        // Any ElementsKind > LAST_FAST_ELEMENTS_KIND jumps here for further
        // dispatch.
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_nonfast);
        const { assert!(LAST_ELEMENTS_KIND as i32 == LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32) };
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32GreaterThanOrEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(elements_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
                )),
            )),
            if_typed_array,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(elements_kind),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    DICTIONARY_ELEMENTS as i32,
                )),
            )),
            if_dictionary,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, slow);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_dictionary);
        CodeAssembler::Comment(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"Dictionary".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a2866.p() }),
            ),
        );
        // TODO(jkummerow): Support storing to dictionary elements.
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, slow);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_typed_array);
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
        receiver_map: TNode<Map>,
        name: TNode<Name>,
        accessor: *mut CodeAssemblerLabel,
        var_accessor_pair: *mut TypedCodeAssemblerVariable<Object>,
        var_accessor_holder: *mut TypedCodeAssemblerVariable<HeapObject>,
        readonly: *mut CodeAssemblerLabel,
        bailout: *mut CodeAssemblerLabel,
    ) {
        rt::local!(ok_to_write, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            ok_to_write,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _ok_to_write = rt::guard(ok_to_write);
        rt::local!(var_holder, TypedCodeAssemblerVariable<HeapObject>);
        TypedCodeAssemblerVariable::<HeapObject>::ctor::<{ PhiMachineRepresentationOf_HeapObject }>(
            var_holder,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_holder = rt::guard(var_holder);
        rt::local!(var_holder_map, TypedCodeAssemblerVariable<Map>);
        TypedCodeAssemblerVariable::<Map>::ctor::<{ PhiMachineRepresentationOf_Map }>(
            var_holder_map,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_holder_map = rt::guard(var_holder_map);
        TypedCodeAssemblerVariable::<HeapObject>::op_assign(
            var_holder,
            TNode::<HeapObject>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(CodeStubAssembler::LoadMapPrototype(
                &raw mut (*this).base.base,
                receiver_map,
            )),
        );
        TypedCodeAssemblerVariable::<Map>::op_assign(
            var_holder_map,
            CodeStubAssembler::LoadMap(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable::<HeapObject>::value(var_holder),
            ),
        );
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            loop_,
            &raw mut (*this).base.base.base_CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_holder as *mut CodeAssemblerVariable, var_holder_map as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, loop_);
        {
            let holder = TypedCodeAssemblerVariable::<HeapObject>::value(var_holder);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNull(
                    &raw mut (*this).base.base,
                    TNode::<Object>::new_T::<HeapObject>(holder),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4f79e.p() }),
                )),
                ok_to_write,
                goto_hint::kNone,
            );
            let holder_map = TypedCodeAssemblerVariable::<Map>::value(var_holder_map);
            let instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, holder_map);
            rt::local!(next_proto, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                next_proto,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _next_proto = rt::guard(next_proto);
            {
                rt::local!(found, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    found,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _found = rt::guard(found);
                rt::local!(found_fast, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    found_fast,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _found_fast = rt::guard(found_fast);
                rt::local!(found_dict, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    found_dict,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _found_dict = rt::guard(found_dict);
                rt::local!(found_global, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    found_global,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _found_global = rt::guard(found_global);
                rt::local!(var_meta_storage, TypedCodeAssemblerVariable<HeapObject>);
                TypedCodeAssemblerVariable::<HeapObject>::ctor::<{ PhiMachineRepresentationOf_HeapObject }>(
                    var_meta_storage,
                    &raw mut (*this).base.base.base_CodeAssembler,
                );
                let _var_meta_storage = rt::guard(var_meta_storage);
                rt::local!(var_entry, TypedCodeAssemblerVariable<IntPtrT>);
                TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                    var_entry,
                    &raw mut (*this).base.base.base_CodeAssembler,
                );
                let _var_entry = rt::guard(var_entry);
                CodeStubAssembler::TryLookupProperty(
                    &raw mut (*this).base.base,
                    holder,
                    holder_map,
                    TNode::<Int32T>::new_T::<Uint16T>(instance_type),
                    name,
                    found_fast,
                    found_dict,
                    found_global,
                    var_meta_storage,
                    var_entry,
                    next_proto,
                    bailout,
                );
                CodeStubAssembler::Bind(&raw mut (*this).base.base, found_fast);
                let descriptors = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_DescriptorArray(
                    &mut CodeAssembler::Cast_T::<HeapObject>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<HeapObject>::value(var_meta_storage),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let name_index = TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry);
                let details =
                    CodeStubAssembler::LoadDetailsByKeyIndex(&raw mut (*this).base.base, descriptors, name_index);
                AccessorAssembler::JumpIfDataProperty(this as *mut AccessorAssembler, details, ok_to_write, readonly);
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
                TypedCodeAssemblerVariable::<HeapObject>::op_assign(var_accessor_holder, holder);
                CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, accessor);
                CodeStubAssembler::Bind(&raw mut (*this).base.base, found_dict);
                let dictionary = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NameDictionary(
                    &mut CodeAssembler::Cast_T::<HeapObject>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<HeapObject>::value(var_meta_storage),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let entry = TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry);
                let details = CodeStubAssembler::LoadDetailsByKeyIndex_T::<
                    NameDictionary,
                    { NameDictionary::kEntryDetailsIndex },
                >(&raw mut (*this).base.base, dictionary, entry);
                AccessorAssembler::JumpIfDataProperty(this as *mut AccessorAssembler, details, ok_to_write, readonly);
                if !accessor.is_null() {
                    // Accessor case.
                    TypedCodeAssemblerVariable::<Object>::op_assign(
                        var_accessor_pair,
                        CodeStubAssembler::LoadValueByKeyIndex_T::<NameDictionary, { NameDictionary::kEntryValueIndex }>(
                            &raw mut (*this).base.base,
                            dictionary,
                            entry,
                        ),
                    );
                    TypedCodeAssemblerVariable::<HeapObject>::op_assign(var_accessor_holder, holder);
                    CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, accessor);
                } else {
                    CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, ok_to_write);
                }
                CodeStubAssembler::Bind(&raw mut (*this).base.base, found_global);
                let dictionary = <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_GlobalDictionary(
                    &mut CodeAssembler::Cast_T::<HeapObject>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<HeapObject>::value(var_meta_storage),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let entry = TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry);
                let property_cell =
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_PropertyCell(&mut CodeAssembler::Cast_T::<
                        Object,
                    >(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeStubAssembler::LoadValueByKeyIndex_T::<
                            GlobalDictionary,
                            { BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::kEntryValueIndex },
                        >(&raw mut (*this).base.base, dictionary, entry),
                        rt::EMPTY.as_ptr(),
                    ));
                let value = CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<PropertyCell>(property_cell),
                    offset_of!(PropertyCell, value_) as i32,
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                        &raw mut (*this).base.base,
                        TNode::<Union_Smi_Object_aab6>::new_T::<Object>(value),
                        TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<TheHole>>(CodeStubAssembler::TheHoleConstant(
                            &raw mut (*this).base.base,
                        )),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_13482.p(),
                        }),
                    )),
                    next_proto,
                    goto_hint::kNone,
                );
                let details = CodeAssembler::Unsigned_TNode_Word32T(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::LoadAndUntagToWord32ObjectField(
                        &raw mut (*this).base.base,
                        TNode::<HeapObject>::new_T::<PropertyCell>(property_cell),
                        offset_of!(PropertyCell, property_details_raw_) as i32,
                    )),
                );
                AccessorAssembler::JumpIfDataProperty(this as *mut AccessorAssembler, details, ok_to_write, readonly);
                if !accessor.is_null() {
                    // Accessor case.
                    TypedCodeAssemblerVariable::<Object>::op_assign(var_accessor_pair, value);
                    TypedCodeAssemblerVariable::<HeapObject>::op_assign(var_accessor_holder, holder);
                    CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, accessor);
                } else {
                    CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, ok_to_write);
                }
            }
            CodeStubAssembler::Bind(&raw mut (*this).base.base, next_proto);
            // Bailout if it can be an integer indexed exotic case.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSTypedArrayInstanceType(
                    &raw mut (*this).base.base,
                    TNode::<Int32T>::new_T::<Uint16T>(instance_type),
                )),
                bailout,
                goto_hint::kNone,
            );
            let proto = TNode::<HeapObject>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(
                CodeStubAssembler::LoadMapPrototype(&raw mut (*this).base.base, holder_map),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNull(
                    &raw mut (*this).base.base,
                    TNode::<Object>::new_T::<HeapObject>(proto),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d2bdb.p() }),
                )),
                ok_to_write,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<HeapObject>::op_assign(var_holder, proto);
            TypedCodeAssemblerVariable::<Map>::op_assign(
                var_holder_map,
                CodeStubAssembler::LoadMap(&raw mut (*this).base.base, proto),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, ok_to_write);
    }

    pub unsafe fn FindCandidateStoreICTransitionMapHandler(
        this: *mut Self,
        map: TNode<Map>,
        name: TNode<Name>,
        slow: *mut CodeAssemblerLabel,
    ) -> TNode<Map> {
        rt::local!(var_transition_map, TypedCodeAssemblerVariable<Map>);
        TypedCodeAssemblerVariable::<Map>::ctor::<{ PhiMachineRepresentationOf_Map }>(
            var_transition_map,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_transition_map = rt::guard(var_transition_map);
        rt::local!(simple_transition, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            simple_transition,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _simple_transition = rt::guard(simple_transition);
        rt::local!(transition_array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            transition_array,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _transition_array = rt::guard(transition_array);
        rt::local!(found_handler_candidate, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            found_handler_candidate,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _found_handler_candidate = rt::guard(found_handler_candidate);
        let maybe_handler = CodeStubAssembler::LoadMaybeWeakObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<Map>(map),
            offset_of!(Map, transitions_or_prototype_info_) as i32,
        );
        // Smi -> slow,
        // Cleared weak reference -> slow
        // weak reference -> simple_transition
        // strong reference -> transition_array
        rt::local!(var_transition_map_or_array, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_transition_map_or_array,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_transition_map_or_array = rt::guard(var_transition_map_or_array);
        CodeStubAssembler::DispatchMaybeObject(
            &raw mut (*this).base.base,
            maybe_handler,
            slow,
            slow,
            simple_transition,
            transition_array,
            var_transition_map_or_array,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, simple_transition);
        TypedCodeAssemblerVariable::<Map>::op_assign(
            var_transition_map,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<Object>::value(var_transition_map_or_array),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, found_handler_candidate);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, transition_array);
        {
            let maybe_handler_map = CodeStubAssembler::LoadMap(
                &raw mut (*this).base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<Object>::value(var_transition_map_or_array),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsTransitionArrayMap(
                    &raw mut (*this).base.base,
                    TNode::<Object>::new_T::<Map>(maybe_handler_map),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f2c39.p() }),
                )),
                slow,
                goto_hint::kNone,
            );
            rt::local!(var_name_index, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_name_index,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_name_index = rt::guard(var_name_index);
            rt::local!(if_found_candidate, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_found_candidate,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_found_candidate = rt::guard(if_found_candidate);
            let transitions = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_TransitionArray(
                &mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<Object>::value(var_transition_map_or_array),
                    rt::EMPTY.as_ptr(),
                ),
            );
            CodeStubAssembler::TransitionLookup(
                &raw mut (*this).base.base,
                name,
                transitions,
                if_found_candidate,
                var_name_index,
                slow,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, if_found_candidate);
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
            const { assert!(property_kind::kData == 0) };
            const { assert!(NONE as i32 == 0) };
            let kKeyToTargetOffset =
                (TransitionArray::kEntryTargetIndex - TransitionArray::kEntryKeyIndex) * kTaggedSize;
            TypedCodeAssemblerVariable::<Map>::op_assign(
                var_transition_map,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<HeapObject>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::GetHeapObjectAssumeWeak(
                        &raw mut (*this).base.base,
                        CodeStubAssembler::internal_LoadArrayElement_T_i32_T_i32_3096_a0579::<TransitionArray, IntPtrT>(
                            &raw mut (*this).base.base,
                            transitions,
                            WeakFixedArray::OffsetOfDataStart_WeakFixedArray(),
                            TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                            kKeyToTargetOffset,
                        ),
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, found_handler_candidate);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, found_handler_candidate);
        TypedCodeAssemblerVariable::<Map>::value(var_transition_map)
    }

    /// If language mode is not provided it is deduced from the feedback slot's
    /// kind.
    pub unsafe fn EmitGenericPropertyStore_ExitPoint_ptr(
        this: *mut Self,
        receiver: TNode<JSReceiver>,
        receiver_map: TNode<Map>,
        instance_type: TNode<Uint16T>,
        p: *const AccessorAssembler_StoreICParameters,
        exit_point: *mut ExitPoint,
        slow: *mut CodeAssemblerLabel,
        maybe_language_mode: Maybe<bool>,
        use_stub_cache: KeyedStoreGenericAssembler_UseStubCache,
    ) {
        // TODO(rmcilroy) Type as Struct once we use a trimmed down
        // LoadAccessorFromFastObject instead of LoadPropertyFromFastObject.
        rt::local!(var_accessor_pair, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_accessor_pair,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_accessor_pair = rt::guard(var_accessor_pair);
        rt::local!(var_accessor_holder, TypedCodeAssemblerVariable<HeapObject>);
        TypedCodeAssemblerVariable::<HeapObject>::ctor::<{ PhiMachineRepresentationOf_HeapObject }>(
            var_accessor_holder,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_accessor_holder = rt::guard(var_accessor_holder);
        rt::local!(fast_properties, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            fast_properties,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _fast_properties = rt::guard(fast_properties);
        rt::local!(dictionary_properties, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            dictionary_properties,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _dictionary_properties = rt::guard(dictionary_properties);
        rt::local!(accessor, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            accessor,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _accessor = rt::guard(accessor);
        rt::local!(readonly, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            readonly,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _readonly = rt::guard(readonly);
        rt::local!(try_stub_cache, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            try_stub_cache,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _try_stub_cache = rt::guard(try_stub_cache);
        let bitfield3 = CodeStubAssembler::LoadMapBitField3(&raw mut (*this).base.base, receiver_map);
        let name = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            AccessorAssembler_StoreICParameters::name(p),
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
                { BitField_bool_21_1::base_kMask_2f521 },
            >(
                &raw mut (*this).base.base,
                TNode::<Word32T>::new_T::<Uint32T>(bitfield3),
            )),
            dictionary_properties,
            fast_properties,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, fast_properties);
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"fast property store".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8470f.p() }),
                ),
            );
            let descriptors = CodeStubAssembler::LoadMapDescriptors(&raw mut (*this).base.base, receiver_map);
            rt::local!(descriptor_found, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                descriptor_found,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _descriptor_found = rt::guard(descriptor_found);
            rt::local!(lookup_transition, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                lookup_transition,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _lookup_transition = rt::guard(lookup_transition);
            rt::local!(var_name_index, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_name_index,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_name_index = rt::guard(var_name_index);
            CodeStubAssembler::DescriptorLookup(
                &raw mut (*this).base.base,
                name,
                descriptors,
                bitfield3,
                if Self::IsAnyDefineOwn(this) { slow } else { descriptor_found },
                var_name_index,
                lookup_transition,
            );
            // When dealing with class fields defined with DefineKeyedOwnIC or
            // DefineNamedOwnIC, use the slow path to check the existing property.
            if !Self::IsAnyDefineOwn(this) {
                CodeStubAssembler::Bind(&raw mut (*this).base.base, descriptor_found);
                {
                    let name_index = TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index);
                    let details =
                        CodeStubAssembler::LoadDetailsByKeyIndex(&raw mut (*this).base.base, descriptors, name_index);
                    rt::local!(data_property, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        data_property,
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _data_property = rt::guard(data_property);
                    AccessorAssembler::JumpIfDataProperty(
                        this as *mut AccessorAssembler,
                        details,
                        data_property,
                        if Self::ShouldReconfigureExisting(this) {
                            std::ptr::null_mut::<CodeAssemblerLabel>()
                        } else {
                            readonly
                        },
                    );
                    if Self::ShouldCallSetter(this) {
                        // Accessor case.
                        // TODO(jkummerow): Implement a trimmed-down
                        // LoadAccessorFromFastObject.
                        CodeStubAssembler::LoadPropertyFromFastObject(
                            &raw mut (*this).base.base,
                            TNode::<HeapObject>::new_T::<JSReceiver>(receiver),
                            receiver_map,
                            descriptors,
                            name_index,
                            details,
                            var_accessor_pair,
                        );
                        TypedCodeAssemblerVariable::<HeapObject>::op_assign(
                            var_accessor_holder,
                            TNode::<HeapObject>::new_T::<JSReceiver>(receiver),
                        );
                        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, accessor);
                    } else {
                        // Handle accessor to data property reconfiguration in runtime.
                        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, slow);
                    }
                    CodeStubAssembler::Bind(&raw mut (*this).base.base, data_property);
                    CodeStubAssembler::CheckForAssociatedProtector(&raw mut (*this).base.base, name, slow);
                    AccessorAssembler::OverwriteExistingFastDataProperty(
                        this as *mut AccessorAssembler,
                        TNode::<HeapObject>::new_T::<JSReceiver>(receiver),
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
            CodeStubAssembler::Bind(&raw mut (*this).base.base, lookup_transition);
            CodeAssembler::Comment(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"lookup transition".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_67fcb.p() }),
                ),
            );
            CodeStubAssembler::CheckForAssociatedProtector(&raw mut (*this).base.base, name, slow);
            let if_not_found: *mut CodeAssemblerLabel =
                if use_stub_cache == Self::kUseStubCache { try_stub_cache } else { slow };
            let transition_map = Self::FindCandidateStoreICTransitionMapHandler(this, receiver_map, name, if_not_found);
            // Validate the transition handler candidate and apply the transition.
            let mut flags = AccessorAssembler::kValidateTransitionHandler;
            if Self::ShouldCheckPrototypeValidity(this) {
                flags = flags | AccessorAssembler::kCheckPrototypeValidity;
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
        CodeStubAssembler::Bind(&raw mut (*this).base.base, dictionary_properties);
        {
            CodeAssembler::Comment(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"dictionary property store".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a3443.p() }),
                ),
            );
            // We checked for LAST_CUSTOM_ELEMENTS_RECEIVER before, which rules out
            // seeing global objects here (which would need special handling).

            rt::local!(var_name_index, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_name_index,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_name_index_2 = rt::guard(var_name_index);
            rt::local!(dictionary_found, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                dictionary_found,
                &raw mut (*this).base.base.base_CodeAssembler,
                var_name_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _dictionary_found = rt::guard(dictionary_found);
            rt::local!(not_found, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                not_found,
                &raw mut (*this).base.base.base_CodeAssembler,
                var_name_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _not_found = rt::guard(not_found);
            let properties =
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_NameDictionary(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::LoadSlowProperties(&raw mut (*this).base.base, receiver),
                    rt::EMPTY.as_ptr(),
                ));
            // When dealing with class fields defined with DefineKeyedOwnIC or
            // DefineNamedOwnIC, use the slow path to check the existing property.
            CodeStubAssembler::NameDictionaryLookup_NameDictionary(
                &raw mut (*this).base.base,
                properties,
                name,
                if Self::IsAnyDefineOwn(this) { slow } else { dictionary_found },
                var_name_index,
                not_found,
                CodeStubAssembler::kFindExistingOrInsertionIndex,
            );
            if !Self::IsAnyDefineOwn(this) {
                CodeStubAssembler::Bind(&raw mut (*this).base.base, dictionary_found);
                {
                    rt::local!(check_const, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        check_const,
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _check_const = rt::guard(check_const);
                    rt::local!(overwrite, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        overwrite,
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _overwrite = rt::guard(overwrite);
                    rt::local!(done, CodeAssemblerLabel);
                    CodeAssemblerLabel::ctor(
                        done,
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeAssemblerLabel::kNonDeferred,
                    );
                    let _done = rt::guard(done);
                    let details = CodeStubAssembler::LoadDetailsByKeyIndex_T::<
                        NameDictionary,
                        { NameDictionary::kEntryDetailsIndex },
                    >(
                        &raw mut (*this).base.base,
                        properties,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                    );
                    AccessorAssembler::JumpIfDataProperty(
                        this as *mut AccessorAssembler,
                        details,
                        check_const,
                        if Self::ShouldReconfigureExisting(this) {
                            std::ptr::null_mut::<CodeAssemblerLabel>()
                        } else {
                            readonly
                        },
                    );
                    if Self::ShouldCallSetter(this) {
                        // Accessor case.
                        TypedCodeAssemblerVariable::<Object>::op_assign(
                            var_accessor_pair,
                            CodeStubAssembler::LoadValueByKeyIndex_T::<
                                NameDictionary,
                                { NameDictionary::kEntryValueIndex },
                            >(
                                &raw mut (*this).base.base,
                                properties,
                                TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                            ),
                        );
                        TypedCodeAssemblerVariable::<HeapObject>::op_assign(
                            var_accessor_holder,
                            TNode::<HeapObject>::new_T::<JSReceiver>(receiver),
                        );
                        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, accessor);
                    } else {
                        // We must reconfigure an accessor property to a data property
                        // here, let the runtime take care of that.
                        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, slow);
                    }
                    CodeStubAssembler::Bind(&raw mut (*this).base.base, check_const);
                    CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, overwrite);
                    CodeStubAssembler::Bind(&raw mut (*this).base.base, overwrite);
                    CodeStubAssembler::CheckForAssociatedProtector(&raw mut (*this).base.base, name, slow);
                    CodeStubAssembler::StoreValueByKeyIndex_NameDictionary(
                        &raw mut (*this).base.base,
                        properties,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                        AccessorAssembler_StoreICParameters::value(p),
                        UPDATE_WRITE_BARRIER,
                    );
                    CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
                    CodeStubAssembler::Bind(&raw mut (*this).base.base, done);
                    ExitPoint::Return(exit_point, AccessorAssembler_StoreICParameters::value(p));
                }
            }
            CodeStubAssembler::Bind(&raw mut (*this).base.base, not_found);
            {
                // TODO(jkummerow): Also add support to correctly handle integer exotic
                // cases for typed arrays and remove this check here.
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSTypedArrayMap(
                        &raw mut (*this).base.base,
                        receiver_map,
                    )),
                    slow,
                    goto_hint::kNone,
                );
                CodeStubAssembler::CheckForAssociatedProtector(&raw mut (*this).base.base, name, slow);
                rt::local!(extensible, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    extensible,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _extensible = rt::guard(extensible);
                rt::local!(is_private_symbol, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    is_private_symbol,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _is_private_symbol = rt::guard(is_private_symbol);
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                        &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                        TNode::<HeapObject>::new_T::<Name>(name),
                    )),
                    is_private_symbol,
                    goto_hint::kNone,
                );
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(
                        CodeStubAssembler::internal_IsSetWord32_TNode_Word32T_3401_342b1::<
                            { BitField_bool_27_1::base_kMask_d522e },
                        >(
                            &raw mut (*this).base.base, TNode::<Word32T>::new_T::<Uint32T>(bitfield3)
                        ),
                    ),
                    extensible,
                    slow,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(&raw mut (*this).base.base, is_private_symbol);
                // For private names, we miss to the runtime which will throw.
                // For private symbols, we extend and store an own property.
                CodeAssembler::Branch_TNode_IntegralT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsAnyPrivateName(
                        &raw mut (*this).base.base,
                        <CodeAssembler_CheckedNode<Name, true>>::to_TNode_Symbol(&mut CodeAssembler::Cast_T::<Name>(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            name,
                            rt::EMPTY.as_ptr(),
                        )),
                    )),
                    slow,
                    extensible,
                    branch_hint::kNone,
                );
                CodeStubAssembler::Bind(&raw mut (*this).base.base, extensible);
                if Self::ShouldCheckPrototype(this) {
                    Self::LookupPropertyOnPrototypeChain(
                        this,
                        receiver_map,
                        name,
                        accessor,
                        var_accessor_pair,
                        var_accessor_holder,
                        if Self::ShouldReconfigureExisting(this) {
                            std::ptr::null_mut::<CodeAssemblerLabel>()
                        } else {
                            readonly
                        },
                        slow,
                    );
                }
                rt::local!(add_dictionary_property_slow, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    add_dictionary_property_slow,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _add_dictionary_property_slow = rt::guard(add_dictionary_property_slow);
                AccessorAssembler::InvalidateValidityCellIfPrototype(
                    this as *mut AccessorAssembler,
                    receiver_map,
                    __Cr_optional_15d95::<TNode<Uint32T>>::__Cr_new_T_389_124fd(bitfield3),
                );
                AccessorAssembler::UpdateMayHaveInterestingProperty(this as *mut AccessorAssembler, properties, name);
                CodeStubAssembler::AddToDictionary_NameDictionary(
                    &raw mut (*this).base.base,
                    properties,
                    name,
                    AccessorAssembler_StoreICParameters::value(p),
                    add_dictionary_property_slow,
                    __Cr_optional_15d95::<TNode<IntPtrT>>::__Cr_new_T_389_124fd(
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                    ),
                );
                ExitPoint::Return(exit_point, AccessorAssembler_StoreICParameters::value(p));
                CodeStubAssembler::Bind(&raw mut (*this).base.base, add_dictionary_property_slow);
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
            CodeStubAssembler::Bind(&raw mut (*this).base.base, accessor);
            {
                rt::local!(not_callable, CodeAssemblerLabel);
                CodeAssemblerLabel::ctor(
                    not_callable,
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssemblerLabel::kNonDeferred,
                );
                let _not_callable = rt::guard(not_callable);
                let accessor_pair = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                    &mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<Object>::value(var_accessor_pair),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                CodeAssembler::GotoIf(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsAccessorInfo(
                        &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                        accessor_pair,
                    )),
                    slow,
                    goto_hint::kNone,
                );
                let setter = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                    &mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeStubAssembler::LoadAccessorPairSetter(
                            &raw mut (*this).base.base,
                            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_AccessorPair(
                                &mut CodeAssembler::Cast_T::<HeapObject>(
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
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsFunctionTemplateInfoMap(
                        &raw mut (*this).base.base,
                        TNode::<Object>::new_T::<Map>(setter_map),
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_81f5a.p(),
                        }),
                    )),
                    slow,
                    goto_hint::kNone,
                );
                CodeAssembler::GotoIfNot(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCallableMap(
                        &raw mut (*this).base.base,
                        setter_map,
                    )),
                    not_callable,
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
                CodeStubAssembler::Bind(&raw mut (*this).base.base, not_callable);
                let mut language_mode = false;
                if Maybe::<bool>::v8_To_T_const_78c1d(&raw const maybe_language_mode, &raw mut language_mode) {
                    if language_mode == language_mode::kStrict {
                        ExitPoint::ReturnCallRuntime_TNode_Smi_ab80(
                            exit_point,
                            Runtime::kThrowTypeError,
                            AccessorAssembler_StoreICParameters::context(p),
                            CodeAssembler::compiler_SmiConstant_T_668_8c835(
                                &raw mut (*this).base.base.base_CodeAssembler,
                                message_template::kNoSetterInCallback,
                            ),
                            name,
                            TypedCodeAssemblerVariable::<HeapObject>::value(var_accessor_holder),
                        );
                    } else {
                        ExitPoint::Return(exit_point, AccessorAssembler_StoreICParameters::value(p));
                    }
                } else {
                    CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_T_1410::<Smi, Name, HeapObject>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        Runtime::kThrowTypeErrorIfStrict,
                        TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                        CodeAssembler::compiler_SmiConstant_T_668_8c835(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            message_template::kNoSetterInCallback,
                        ),
                        name,
                        TypedCodeAssemblerVariable::<HeapObject>::value(var_accessor_holder),
                    );
                    ExitPoint::Return(exit_point, AccessorAssembler_StoreICParameters::value(p));
                }
            }
        }
        if !Self::ShouldReconfigureExisting(this) && !Self::IsAnyDefineOwn(this) {
            CodeStubAssembler::Bind(&raw mut (*this).base.base, readonly);
            let mut language_mode = false;
            if Maybe::<bool>::v8_To_T_const_78c1d(&raw const maybe_language_mode, &raw mut language_mode) {
                if language_mode == language_mode::kStrict {
                    let type_ = CodeStubAssembler::Typeof(
                        &raw mut (*this).base.base,
                        TNode::<Object>::new_T::<JSAny>(AccessorAssembler_StoreICParameters::receiver(p)),
                        __Cr_optional_15d95::<TNode<UintPtrT>>::__Cr_new_0c043(),
                        __Cr_optional_15d95::<TNode<HeapObject>>::__Cr_new_0c043(),
                    );
                    CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
                        &raw mut (*this).base.base,
                        AccessorAssembler_StoreICParameters::context(p),
                        message_template::kStrictReadOnlyProperty,
                        __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<Name>(name),
                        __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<String_>(type_),
                        __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<JSAny>(
                            AccessorAssembler_StoreICParameters::receiver(p),
                        ),
                    );
                } else {
                    ExitPoint::Return(exit_point, AccessorAssembler_StoreICParameters::value(p));
                }
            } else {
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_T_T_1410::<Smi, Name, String_, JSAny, Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    Runtime::kThrowTypeErrorIfStrict,
                    TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                    CodeAssembler::compiler_SmiConstant_T_668_8c835(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        message_template::kStrictReadOnlyProperty,
                    ),
                    name,
                    CodeStubAssembler::Typeof(
                        &raw mut (*this).base.base,
                        TNode::<Object>::new_T::<JSAny>(AccessorAssembler_StoreICParameters::receiver(p)),
                        __Cr_optional_15d95::<TNode<UintPtrT>>::__Cr_new_0c043(),
                        __Cr_optional_15d95::<TNode<HeapObject>>::__Cr_new_0c043(),
                    ),
                    AccessorAssembler_StoreICParameters::receiver(p),
                );
                ExitPoint::Return(exit_point, AccessorAssembler_StoreICParameters::value(p));
            }
        }
        if use_stub_cache == Self::kUseStubCache {
            CodeStubAssembler::Bind(&raw mut (*this).base.base, try_stub_cache);
            // Do megamorphic cache lookup only for Api objects where it definitely
            // pays off.
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSApiObjectInstanceType(
                    &raw mut (*this).base.base,
                    TNode::<Int32T>::new_T::<Uint16T>(instance_type),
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
            rt::local!(var_handler, TypedCodeAssemblerVariable<MaybeObject>);
            TypedCodeAssemblerVariable::<MaybeObject>::ctor::<{ PhiMachineRepresentationOf_MaybeObject }>(
                var_handler,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_handler = rt::guard(var_handler);
            rt::local!(found_handler, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
                found_handler,
                &raw mut (*this).base.base.base_CodeAssembler,
                var_handler as *mut CodeAssemblerVariable,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _found_handler = rt::guard(found_handler);
            rt::local!(stub_cache_miss, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                stub_cache_miss,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _stub_cache_miss = rt::guard(stub_cache_miss);
            AccessorAssembler::TryProbeStubCache(
                this as *mut AccessorAssembler,
                AccessorAssembler_StoreICParameters::stub_cache(
                    p,
                    CodeAssembler::isolate(&raw const (*this).base.base.base_CodeAssembler),
                ),
                TNode::<JSAny>::new_T::<JSReceiver>(receiver),
                receiver_map,
                name,
                found_handler,
                var_handler,
                stub_cache_miss,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, found_handler);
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
                TypedCodeAssemblerVariable::<MaybeObject>::value(var_handler),
                stub_cache_miss,
                accessor_assembler_ic_mode::kNonGlobalIC,
                AccessorAssembler::kOnlyProperties,
            );
            CodeStubAssembler::Bind(&raw mut (*this).base.base, stub_cache_miss);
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
                TNode::<Object>::new_T::<Context>(AccessorAssembler_StoreICParameters::context(p)),
                AccessorAssembler_StoreICParameters::value(p),
                AccessorAssembler_StoreICParameters::slot(p),
                AccessorAssembler_StoreICParameters::vector(p),
                AccessorAssembler_StoreICParameters::receiver(p),
                name,
            );
        }
    }

    /// Helper that is used by the public KeyedStoreGeneric, KeyedStoreMegamorphic
    /// and StoreProperty.
    /// Helper that is used by the public KeyedStoreGeneric and by StoreProperty.
    pub unsafe fn KeyedStoreGeneric_TNode_Context(
        this: *mut Self,
        context: TNode<Context>,
        receiver_maybe_smi: TNode<JSAny>,
        key: TNode<Object>,
        value: TNode<Object>,
        language_mode: Maybe<bool>,
        use_stub_cache: KeyedStoreGenericAssembler_UseStubCache,
        slot: TNode<TaggedIndex>,
        maybe_vector: TNode<HeapObject>,
    ) {
        rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_index,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_index = rt::guard(var_index);
        rt::local!(var_unique, TypedCodeAssemblerVariable<Name>);
        TypedCodeAssemblerVariable::<Name>::ctor::<{ PhiMachineRepresentationOf_Name }>(
            var_unique,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_unique = rt::guard(var_unique);
        rt::local!(if_index, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            if_index,
            &raw mut (*this).base.base.base_CodeAssembler,
            var_index as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_index = rt::guard(if_index);
        rt::local!(if_unique_name, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_unique_name,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_unique_name = rt::guard(if_unique_name);
        rt::local!(not_internalized, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            not_internalized,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_internalized = rt::guard(not_internalized);
        rt::local!(slow, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(slow, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _slow = rt::guard(slow);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<JSAny>(receiver_maybe_smi),
            )),
            slow,
            goto_hint::kNone,
        );
        let receiver =
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSAnyNotSmi(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                receiver_maybe_smi,
                rt::EMPTY.as_ptr(),
            ));
        let receiver_map =
            CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode::<HeapObject>::new_T::<JSAnyNotSmi>(receiver));
        let instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, receiver_map);
        // Receivers requiring non-standard element accesses (interceptors, access
        // checks, strings and string wrappers, proxies) are handled in the runtime.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCustomElementsReceiverInstanceType(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint16T>(instance_type),
            )),
            slow,
            goto_hint::kNone,
        );
        CodeStubAssembler::TryToName(
            &raw mut (*this).base.base,
            key,
            if_index,
            var_index,
            if_unique_name,
            var_unique,
            slow,
            not_internalized,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_index);
        CodeAssembler::Comment(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler_MessageWithSourceLocation::new(
                c"integer index".as_ptr(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6644a.p() }),
            ),
        );
        Self::EmitGenericElementStore(
            this,
            <CodeAssembler_CheckedNode<JSAnyNotSmi, true>>::to_TNode_JSObject(
                &mut CodeAssembler::Cast_T::<JSAnyNotSmi>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            receiver_map,
            instance_type,
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
            value,
            context,
            slow,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_unique_name);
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
                TNode::<Object>::new_T::<Name>(TypedCodeAssemblerVariable::<Name>::value(var_unique)),
                value,
                __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                slot,
                maybe_vector,
                accessor_assembler_store_ic_mode::kDefault,
            );
            let mut direct_exit = ExitPoint::new(&raw mut (*this).base.base);
            let _direct_exit = rt::guard(&raw mut direct_exit);
            Self::EmitGenericPropertyStore_ExitPoint_ptr(
                this,
                <CodeAssembler_CheckedNode<JSAnyNotSmi, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<
                    JSAnyNotSmi,
                >(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                )),
                receiver_map,
                instance_type,
                &raw const p,
                &raw mut direct_exit,
                slow,
                language_mode,
                use_stub_cache,
            );
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, not_internalized);
        if FlagValues::internalize_on_the_fly.to_bool() {
            CodeStubAssembler::TryInternalizeString(
                &raw mut (*this).base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    key,
                    rt::EMPTY.as_ptr(),
                )),
                if_index,
                var_index,
                if_unique_name,
                var_unique,
                slow,
                slow,
            );
        } else {
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, slow);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, slow);
        if Self::IsSet(this) || Self::IsDefineNamedOwn(this) {
            // The DefineNamedOwnIC hacky reuse should never reach here.
            CodeAssembler::Comment(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler_MessageWithSourceLocation::new(
                    c"KeyedStoreGeneric_slow".as_ptr(),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_17293.p() }),
                ),
            );
            CodeAssembler::compiler_TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_TNode_Ob_6980f::<JSAnyNotSmi>(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kSetKeyedProperty,
                TNode::<Object>::new_T::<Context>(context),
                receiver,
                key,
                value,
            );
        } else if Self::IsDefineKeyedOwn(this) {
            CodeAssembler::compiler_TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_TNode_Ob_6980f::<JSAnyNotSmi>(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kDefineObjectOwnProperty,
                TNode::<Object>::new_T::<Context>(context),
                receiver,
                key,
                value,
            );
        } else {
            let flags = CodeAssembler::compiler_SmiConstant_T_668_8c835(
                &raw mut (*this).base.base.base_CodeAssembler,
                define_keyed_own_property_in_literal_flag::kNoFlags,
            );
            let invalid_slot = CodeAssembler::TaggedIndexConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                FeedbackSlot::Invalid().ToInt() as isize,
            );
            CodeAssembler::compiler_TailCallRuntime_FunctionId_TNode_Object_T_TNode_Object_TNode_Ob_fa25f::<
                JSAnyNotSmi,
                Smi,
                ReadOnly<Undefined>,
                TaggedIndex,
            >(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kDefineKeyedOwnPropertyInLiteral,
                TNode::<Object>::new_T::<Context>(context),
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
            v8_Nothing_135_9b137(),
            Self::kDontUseStubCache,
            TNode::<TaggedIndex>::new(),
            TNode::<HeapObject>::new(),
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
            v8_Nothing_135_9b137(),
            Self::kUseStubCache,
            slot,
            maybe_vector,
        );
    }

    /// This does [[Set]] or [[CreateDataProperty]] but it's more generic than
    /// the above. It is essentially the same as "KeyedStoreGeneric" but does not
    /// use feedback slot and uses a hardcoded LanguageMode instead of trying
    /// to deduce it from the feedback slot's kind.
    pub unsafe fn StoreProperty(
        this: *mut Self,
        context: TNode<Context>,
        receiver: TNode<JSAny>,
        key: TNode<Object>,
        value: TNode<Object>,
        language_mode: LanguageMode,
    ) {
        Self::KeyedStoreGeneric_TNode_Context(
            this,
            context,
            receiver,
            key,
            value,
            v8_Just_T_140_d378b::<LanguageMode>(language_mode),
            Self::kDontUseStubCache,
            TNode::<TaggedIndex>::new(),
            TNode::<HeapObject>::new(),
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
        rt::local!(miss, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(miss, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _miss = rt::guard(miss);
        rt::local!(store_property, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            store_property,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _store_property = rt::guard(store_property);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<JSAny>(receiver_maybe_smi),
            )),
            miss,
            goto_hint::kNone,
        );
        let receiver =
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSAnyNotSmi(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                receiver_maybe_smi,
                rt::EMPTY.as_ptr(),
            ));
        let receiver_map =
            CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode::<HeapObject>::new_T::<JSAnyNotSmi>(receiver));
        let instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, receiver_map);
        // Receivers requiring non-standard element accesses (interceptors, access
        // checks, strings and string wrappers, proxies) are handled in the runtime.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSpecialReceiverInstanceType(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint16T>(instance_type),
            )),
            miss,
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
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            TNode::<TaggedIndex>::new(),
            TNode::<HeapObject>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base,
            )),
            if Self::IsDefineNamedOwn(this) {
                accessor_assembler_store_ic_mode::kDefineNamedOwn
            } else {
                accessor_assembler_store_ic_mode::kDefault
            },
        );
        Self::EmitGenericPropertyStore(
            this,
            <CodeAssembler_CheckedNode<JSAnyNotSmi, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<
                JSAnyNotSmi,
            >(
                &raw mut (*this).base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
            receiver_map,
            instance_type,
            &raw const p,
            miss,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, miss);
        let runtime: Runtime_FunctionId =
            if Self::IsDefineNamedOwn(this) { Runtime::kDefineNamedOwnIC_Miss } else { Runtime::kStoreIC_Miss };
        let slot = CodeAssembler::TaggedIndexConstant(
            &raw mut (*this).base.base.base_CodeAssembler,
            FeedbackSlot::Invalid().ToInt() as isize,
        );
        CodeAssembler::TailCallRuntime_FunctionId_TNode_Object_TNode_Object_T_T_T_TNod::<
            TaggedIndex,
            ReadOnly<Undefined>,
            JSAny,
        >(
            &raw mut (*this).base.base.base_CodeAssembler,
            runtime,
            TNode::<Object>::new_T::<Context>(context),
            value,
            slot,
            CodeStubAssembler::UndefinedConstant(&raw mut (*this).base.base),
            receiver_maybe_smi,
            name,
        );
    }

    /// Generates code for [[Set]] or [[CreateDataProperty]] operation,
    /// the |unique_name| is supposed to be unique otherwise this code will
    /// always go to runtime.
    pub unsafe fn StoreProperty_TNode_JSReceiver(
        this: *mut Self,
        context: TNode<Context>,
        receiver: TNode<JSReceiver>,
        is_simple_receiver: TNode<BoolT>,
        unique_name: TNode<Name>,
        value: TNode<Object>,
        language_mode: LanguageMode,
    ) {
        let receiver_map =
            CodeStubAssembler::LoadMap(&raw mut (*this).base.base, TNode::<HeapObject>::new_T::<JSReceiver>(receiver));
        let p = AccessorAssembler::MakeStoreICParameters_TNode_JSAnyNotSmi(
            this as *mut AccessorAssembler,
            context,
            TNode::<JSAnyNotSmi>::new_T::<JSReceiver>(receiver),
            receiver_map,
            TNode::<Object>::new_T::<Name>(unique_name),
            value,
            __Cr_optional_15d95::<TNode<Smi>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            TNode::<TaggedIndex>::new(),
            TNode::<HeapObject>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base,
            )),
            accessor_assembler_store_ic_mode::kDefault,
        );
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        rt::local!(slow, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(slow, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _slow = rt::guard(slow);
        let mut exit_point: ExitPoint = {
            rt::temp!(t_1, __Cr_function_fn_b4b16);
            __Cr_function_fn_b4b16::__Cr_ctor_Lambda_void_Lambda_647_a2895(
                t_1.p(),
                KeyedStoreGenericAssembler_StoreProperty_Lambda { this_: this, done },
            );
            ExitPoint::new_function_fn_ref(&raw mut (*this).base.base, t_1.live())
        };
        let _exit_point = rt::guard(&raw mut exit_point);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(is_simple_receiver),
            slow,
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
            slow,
            v8_Just_T_140_d378b::<LanguageMode>(language_mode),
            Self::kDontUseStubCache,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, slow);
        if Self::IsDefineKeyedOwnInLiteral(this) {
            let flags = CodeAssembler::compiler_SmiConstant_T_668_8c835(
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
                TNode::<Object>::new_T::<Context>(context),
                receiver,
                unique_name,
                value,
                flags,
                AccessorAssembler_StoreICParameters::vector(&raw const p),
                slot,
            );
        } else {
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_TNode_Object_1410::<JSReceiver, Name>(
                &raw mut (*this).base.base.base_CodeAssembler,
                Runtime::kSetKeyedProperty,
                TNode::<Object>::new_T::<Context>(context),
                receiver,
                unique_name,
                value,
            );
        }
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, done);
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
    pub unsafe fn call(this: *const Self, result: TNode<Object>) {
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
