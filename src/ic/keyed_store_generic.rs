// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/keyed-store-generic.cc, src/ic/keyed-store-generic.h

use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_maybe::{Maybe, just};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_95;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::{BitFieldBool21, BitFieldBool27};
use crate::src::builtins::builtins_array_gen::Call;
use crate::src::builtins::copies::include::v8_maybe::nothing;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1052_VALUE, SOURCE_LOCATION_IMPL_1070_VALUE, SOURCE_LOCATION_IMPL_1100_VALUE,
    SOURCE_LOCATION_IMPL_1131_VALUE, SOURCE_LOCATION_IMPL_1244_VALUE, SOURCE_LOCATION_IMPL_1318_VALUE,
    SOURCE_LOCATION_IMPL_1408_VALUE, SOURCE_LOCATION_IMPL_1449_VALUE, SOURCE_LOCATION_IMPL_151_VALUE,
    SOURCE_LOCATION_IMPL_1563_VALUE, SOURCE_LOCATION_IMPL_161_VALUE, SOURCE_LOCATION_IMPL_1800_VALUE,
    SOURCE_LOCATION_IMPL_1828_VALUE, SOURCE_LOCATION_IMPL_1902_VALUE, SOURCE_LOCATION_IMPL_190_VALUE,
    SOURCE_LOCATION_IMPL_1946_VALUE, SOURCE_LOCATION_IMPL_1998_VALUE, SOURCE_LOCATION_IMPL_2008_VALUE,
    SOURCE_LOCATION_IMPL_305_VALUE, SOURCE_LOCATION_IMPL_34_VALUE, SOURCE_LOCATION_IMPL_387_VALUE,
    SOURCE_LOCATION_IMPL_426_VALUE, SOURCE_LOCATION_IMPL_451_VALUE, SOURCE_LOCATION_IMPL_480_VALUE,
    SOURCE_LOCATION_IMPL_484_VALUE, SOURCE_LOCATION_IMPL_499_VALUE, SOURCE_LOCATION_IMPL_508_VALUE,
    SOURCE_LOCATION_IMPL_633_VALUE, SOURCE_LOCATION_IMPL_674_VALUE, SOURCE_LOCATION_IMPL_714_VALUE,
    SOURCE_LOCATION_IMPL_732_VALUE, SOURCE_LOCATION_IMPL_790_VALUE, SOURCE_LOCATION_IMPL_800_VALUE,
    SOURCE_LOCATION_IMPL_906_VALUE, SOURCE_LOCATION_IMPL_914_VALUE, SOURCE_LOCATION_IMPL_941_VALUE,
    SOURCE_LOCATION_IMPL_943_VALUE, SOURCE_LOCATION_IMPL_944_VALUE, SOURCE_LOCATION_IMPL_963_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT, PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T,
    PHI_MACHINE_REPRESENTATION_OF_MAP, PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT, PHI_MACHINE_REPRESENTATION_OF_NAME,
};
use crate::src::codegen::code_stub_assembler::{CodeStubAssembler, LookupMode};
use crate::src::codegen::define_code_stub_assembler_macros::bind_2;
use crate::src::codegen::interface_descriptors::{
    StoreNoFeedbackDescriptorParameterIndices, StoreWithVectorDescriptorParameterIndices,
};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{
    BoolT, Int32T, IntPtrT, IntegralT, MachineRepresentationOf, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, Uint16T,
    Uint32T, UintPtrT, Word32T, WordT,
};
use crate::src::common::globals::{
    BranchHint, DefineKeyedOwnPropertyInLiteralFlag, GotoHint, INT32_SIZE, LanguageMode, TAGGED_SIZE,
    UNDEFINED_NAN_INT64, UNDEFINED_NAN_LOWER32, UNDEFINED_NAN_UPPER32,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState,
    CodeAssemblerVariable, MessageWithSourceLocation, TypedCodeAssemblerVariable, cast_4,
};
use crate::src::flags::flags::FlagValues;
use crate::src::ic::accessor_assembler::{
    AccessorAssembler, ElementSupport, ExitPoint, ICMode, StoreICMode, StoreICParameters, StoreTransitionMapFlags,
};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::dictionary::{
    BaseNameDictionary, GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape,
};
use crate::src::objects::elements_kind::{ElementsKind, get_holey_elements_kind};
use crate::src::objects::fixed_array::WeakFixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{NONE, PropertyDetails, PropertyKind};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::union::{UnionBigInt_2, UnionHeapNumberBigInt, UnionHeapObject, UnionObject};
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::utils::FeedbackSlot;
use rt::offset_of;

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

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StoreMode {
    /// kSet implements [[Set]] in the spec and traverses the prototype
    /// chain to invoke setters. it's used by KeyedStoreIC and StoreIC to
    /// set the properties when there is no feedback.
    Set,
    /// DefineKeyedOwnInLiteral implements [[create_data_property]] in the spec,
    /// and it assumes that the receiver is a JSObject that is created by us.
    /// It is used by Object.fromEntries(), CloneObjectIC and
    /// StoreInArrayLiteralIC to define a property in an object without
    /// traversing the prototype chain.
    /// TODO(v8:12548): merge this into the more generic DefineKeyedOwn.
    DefineKeyedOwnInLiteral,
    /// DefineNamedOwn implements [[create_data_property]] but it can deal with
    /// user-defined receivers such as a JSProxy. It also assumes that the key
    /// is statically known. It's used to initialize named roperties in object
    /// literals and named public class fields.
    DefineNamedOwn,
    /// DefineKeyedOwn implements [[create_data_property]], but it can deal with
    /// user-defined receivers such as a JSProxy, and for private class fields,
    /// it will throw if the field does already exist. It's different from
    /// DefineNamedOwn in that it does not assume the key is statically known.
    /// It's used to initialized computed public class fields and private
    /// class fields.
    DefineKeyedOwn,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyedStoreGenericAssembler {
    pub base: AccessorAssembler,
    pub mode: StoreMode,
}

impl KeyedStoreGenericAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AccessorAssembler::destroy(this as *mut AccessorAssembler); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UpdateLength {
    DontChangeLength,
    IncrementLengthByOne,
    BumpLengthWithGap,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyedStoreGenericAssemblerUseStubCache {
    UseStubCache,
    DontUseStubCache,
}

impl KeyedStoreGenericAssembler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState, mode: StoreMode) {
        AccessorAssembler::construct(this as *mut AccessorAssembler, state);
        (*this).mode = mode;
    }

    #[inline]
    pub unsafe fn emit_generic_property_store(
        this: *mut Self,
        receiver: TNode<JSReceiver>,
        receiver_map: TNode<Map>,
        instance_type: TNode<Uint16T>,
        p: *const StoreICParameters,
        slow: *mut CodeAssemblerLabel,
    ) {
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(&raw mut (*this).base.base));
        Self::emit_generic_property_store_exit_point(
            this,
            receiver,
            receiver_map,
            instance_type,
            p,
            &raw mut direct_exit,
            slow,
            nothing(),
            KeyedStoreGenericAssemblerUseStubCache::DontUseStubCache,
        );
    }

    #[inline]
    pub unsafe fn is_set(this: *const Self) -> bool { matches!((*this).mode, StoreMode::Set) }

    #[inline]
    pub unsafe fn is_define_keyed_own_in_literal(this: *const Self) -> bool {
        matches!((*this).mode, StoreMode::DefineKeyedOwnInLiteral)
    }

    #[inline]
    pub unsafe fn is_define_named_own(this: *const Self) -> bool { matches!((*this).mode, StoreMode::DefineNamedOwn) }

    #[inline]
    pub unsafe fn is_define_keyed_own(this: *const Self) -> bool { matches!((*this).mode, StoreMode::DefineKeyedOwn) }

    #[inline]
    pub unsafe fn is_any_define_own(this: *const Self) -> bool {
        Self::is_define_named_own(this) || Self::is_define_keyed_own(this)
    }

    #[inline]
    pub unsafe fn should_check_prototype(this: *const Self) -> bool { Self::is_set(this) }

    #[inline]
    pub unsafe fn should_reconfigure_existing(this: *const Self) -> bool { Self::is_define_keyed_own_in_literal(this) }

    #[inline]
    pub unsafe fn should_call_setter(this: *const Self) -> bool { Self::is_set(this) }

    #[inline]
    pub unsafe fn should_check_prototype_validity(this: *const Self) -> bool {
        // We don't do this for "in-literal" stores, because it is impossible for
        // the target object to be a "prototype".
        // We don't need the prototype validity check for "own" stores, because
        // we don't care about the prototype chain.
        // Thus, we need the prototype check only for ordinary stores.
        Self::is_set(this)
    }
}

impl rt::Destroy for KeyedStoreGenericAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedStoreGenericAssembler) { KeyedStoreGenericAssembler::destroy(this) }
}

impl KeyedStoreMegamorphicGenerator {
    pub unsafe fn generate(state: *mut CodeAssemblerState) {
        rt::object!(assembler = KeyedStoreGenericAssembler::construct(state, StoreMode::Set));
        KeyedStoreGenericAssembler::keyed_store_megamorphic(assembler);
    }
}

impl KeyedStoreGenericGenerator {
    pub unsafe fn generate(state: *mut CodeAssemblerState) {
        rt::object!(assembler = KeyedStoreGenericAssembler::construct(state, StoreMode::Set));
        KeyedStoreGenericAssembler::keyed_store_generic(assembler);
    }
}

impl DefineKeyedOwnGenericGenerator {
    pub unsafe fn generate(state: *mut CodeAssemblerState) {
        rt::object!(assembler = KeyedStoreGenericAssembler::construct(state, StoreMode::DefineKeyedOwn));
        KeyedStoreGenericAssembler::keyed_store_generic(assembler);
    }
}

impl StoreICNoFeedbackGenerator {
    pub unsafe fn generate(state: *mut CodeAssemblerState) {
        rt::object!(assembler = KeyedStoreGenericAssembler::construct(state, StoreMode::Set));
        KeyedStoreGenericAssembler::store_ic_no_feedback(assembler);
    }
}

impl DefineNamedOwnICNoFeedbackGenerator {
    pub unsafe fn generate(state: *mut CodeAssemblerState) {
        // TODO(v8:12548): it's a hack to reuse KeyedStoreGenericAssembler for
        // define_named_own_ic, we should separate it out.
        rt::object!(assembler = KeyedStoreGenericAssembler::construct(state, StoreMode::DefineNamedOwn));
        KeyedStoreGenericAssembler::store_ic_no_feedback(assembler);
    }
}

impl KeyedStoreGenericGenerator {
    /// Building block for fast path of Object.assign implementation.
    pub unsafe fn set_property_js_receiver(
        state: *mut CodeAssemblerState,
        context: TNode<Context>,
        receiver: TNode<JSReceiver>,
        is_simple_receiver: TNode<BoolT>,
        name: TNode<Name>,
        value: TNode<Object>,
        language_mode: LanguageMode,
    ) {
        rt::object!(assembler = KeyedStoreGenericAssembler::construct(state, StoreMode::Set));
        KeyedStoreGenericAssembler::store_property_js_receiver(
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
    /// key does not have to be unique. Essentially the same as keyed_store_generic.
    pub unsafe fn set_property(
        state: *mut CodeAssemblerState,
        context: TNode<Context>,
        receiver: TNode<UnionHeapNumberBigInt>,
        key: TNode<Object>,
        value: TNode<Object>,
        language_mode: LanguageMode,
    ) {
        rt::object!(assembler = KeyedStoreGenericAssembler::construct(state, StoreMode::Set));
        KeyedStoreGenericAssembler::store_property(assembler, context, receiver, key, value, language_mode);
    }

    pub unsafe fn create_data_property(
        state: *mut CodeAssemblerState,
        context: TNode<Context>,
        receiver: TNode<JSObject>,
        key: TNode<Object>,
        value: TNode<Object>,
    ) {
        rt::object!(assembler = KeyedStoreGenericAssembler::construct(state, StoreMode::DefineKeyedOwnInLiteral));
        KeyedStoreGenericAssembler::store_property(
            assembler,
            context,
            TNode::<UnionHeapNumberBigInt>::from_t_node_js_object(receiver),
            key,
            value,
            LanguageMode::Strict,
        );
    }
}

impl KeyedStoreGenericAssembler {
    pub unsafe fn branch_if_prototypes_may_have_read_only_elements(
        this: *mut Self,
        receiver_map: TNode<Map>,
        maybe_read_only_elements: *mut CodeAssemblerLabel,
        only_fast_writable_elements: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            var_map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        TypedCodeAssemblerVariable::<Map>::assign(var_map, receiver_map);
        rt::object!(
            loop_body = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base.base_code_assembler,
                var_map as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_body);
        bind_2!(this, loop_body);
        let map = TypedCodeAssemblerVariable::<Map>::value(var_map);
        let prototype = TNode::<HeapObject>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
            &raw mut (*this).base.base,
            map,
        ));
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null(
                &raw mut (*this).base.base,
                TNode::<Object>::from_t_node_heap_object(prototype),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_963_VALUE.p() }),
            )),
            only_fast_writable_elements,
            GotoHint::None,
        );
        let prototype_map = CodeStubAssembler::load_map(&raw mut (*this).base.base, prototype);
        TypedCodeAssemblerVariable::<Map>::assign(var_map, prototype_map);
        let instance_type = CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base, prototype_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_custom_elements_receiver_instance_type(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
            )),
            maybe_read_only_elements,
            GotoHint::None,
        );
        let elements_kind = CodeStubAssembler::load_map_elements_kind(&raw mut (*this).base.base, prototype_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_fast_or_non_extensible_or_sealed_elements_kind(
                &raw mut (*this).base.base,
                elements_kind,
            )),
            loop_body,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    ElementsKind::NO_ELEMENTS as i32,
                )),
            )),
            loop_body,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, maybe_read_only_elements);
    }

    pub unsafe fn try_rewrite_elements(
        this: *mut Self,
        receiver: TNode<JSObject>,
        receiver_map: TNode<Map>,
        elements: TNode<FixedArrayBase>,
        native_context: TNode<NativeContext>,
        from_kind: ElementsKind,
        to_kind: ElementsKind,
        bailout: *mut CodeAssemblerLabel,
    ) {
        let holey_from_kind = get_holey_elements_kind(from_kind);
        let holey_to_kind = get_holey_elements_kind(to_kind);
        if AllocationSite::should_track_with_to(from_kind, to_kind) {
            CodeStubAssembler::trap_allocation_site_in_cache(&raw mut (*this).base.base, receiver, bailout);
        }
        rt::object!(
            perform_transition = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            check_holey_map = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            var_target_map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        // Check if the receiver has the default |from_kind| map.
        let packed_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
            &raw mut (*this).base.base,
            from_kind,
            native_context,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_not_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_map(receiver_map),
                TNode::<UnionObject>::from_t_node_map(packed_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_674_VALUE.p() }),
            )),
            check_holey_map,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<Map>::assign(
            var_target_map,
            <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    Context::array_map_index(to_kind),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, perform_transition);
        // Check if the receiver has the default |holey_from_kind| map.
        bind_2!(this, check_holey_map);
        let holey_map = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
            &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
            TNode::<Context>::from_t_node_native_context(native_context),
            Context::array_map_index(holey_from_kind),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_not_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_map(receiver_map),
                TNode::<UnionObject>::from_t_node_object(holey_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1902_VALUE.p() }),
            )),
            bailout,
            GotoHint::None,
        );
        TypedCodeAssemblerVariable::<Map>::assign(
            var_target_map,
            <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    Context::array_map_index(holey_to_kind),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, perform_transition);
        // Found a supported transition target map, perform the transition!
        bind_2!(this, perform_transition);
        if CodeStubAssembler::is_double_elements_kind(&raw mut (*this).base.base, from_kind)
            != CodeStubAssembler::is_double_elements_kind(&raw mut (*this).base.base, to_kind)
        {
            let capacity = CodeStubAssembler::load_fixed_array_base_length(&raw mut (*this).base.base, elements);
            CodeStubAssembler::grow_elements_capacity(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_object(receiver),
                elements,
                from_kind,
                to_kind,
                capacity,
                capacity,
                bailout,
            );
        }
        CodeStubAssembler::store_map(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_object(receiver),
            TypedCodeAssemblerVariable::<Map>::value(var_target_map),
        );
    }

    pub unsafe fn try_change_to_holey_map_helper(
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
        let packed_map = CodeStubAssembler::load_js_array_elements_map_elements_kind(
            &raw mut (*this).base.base,
            packed_kind,
            native_context,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_not_equal(
                &raw mut (*this).base.base,
                TNode::<UnionObject>::from_t_node_map(receiver_map),
                TNode::<UnionObject>::from_t_node_map(packed_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1563_VALUE.p() }),
            )),
            map_mismatch,
            GotoHint::None,
        );
        if AllocationSite::should_track_with_to(packed_kind, holey_kind) {
            CodeStubAssembler::trap_allocation_site_in_cache(&raw mut (*this).base.base, receiver, bailout);
        }
        let holey_map =
            <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    Context::array_map_index(holey_kind),
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeStubAssembler::store_map(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_object(receiver),
            holey_map,
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
    }

    pub unsafe fn try_change_to_holey_map(
        this: *mut Self,
        receiver: TNode<JSObject>,
        receiver_map: TNode<Map>,
        current_elements_kind: TNode<Word32T>,
        context: TNode<Context>,
        packed_kind: ElementsKind,
        bailout: *mut CodeAssemblerLabel,
    ) {
        let holey_kind = get_holey_elements_kind(packed_kind);
        rt::object!(
            already_holey = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base.base_code_assembler,
                current_elements_kind,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    holey_kind as i32,
                )),
            )),
            already_holey,
            GotoHint::None,
        );
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        Self::try_change_to_holey_map_helper(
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
        bind_2!(this, already_holey);
    }

    pub unsafe fn try_change_to_holey_map_multi(
        this: *mut Self,
        receiver: TNode<JSObject>,
        receiver_map: TNode<Map>,
        current_elements_kind: TNode<Word32T>,
        context: TNode<Context>,
        packed_kind: ElementsKind,
        packed_kind_2: ElementsKind,
        bailout: *mut CodeAssemblerLabel,
    ) {
        let holey_kind = get_holey_elements_kind(packed_kind);
        let holey_kind_2 = get_holey_elements_kind(packed_kind_2);
        rt::object!(
            already_holey = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            check_other_kind = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base.base_code_assembler,
                current_elements_kind,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    holey_kind as i32,
                )),
            )),
            already_holey,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base.base_code_assembler,
                current_elements_kind,
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    holey_kind_2 as i32,
                )),
            )),
            already_holey,
            GotoHint::None,
        );
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        Self::try_change_to_holey_map_helper(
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
        bind_2!(this, check_other_kind);
        Self::try_change_to_holey_map_helper(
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
        bind_2!(this, already_holey);
    }

    pub unsafe fn maybe_update_length_and_return(
        this: *mut Self,
        receiver: TNode<JSObject>,
        index: TNode<IntPtrT>,
        value: TNode<Object>,
        update_length: UpdateLength,
    ) {
        if !matches!(update_length, UpdateLength::DontChangeLength) {
            let new_length = CodeStubAssembler::smi_tag(
                &raw mut (*this).base.base,
                CodeAssembler::signed_word_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base.base_code_assembler,
                        index,
                        CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 1),
                    )),
                ),
            );
            CodeStubAssembler::store_object_field_no_write_barrier_i32::<
                Smi,
                { MachineRepresentationOf::<Smi>::VALUE as u8 },
            >(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_object(receiver),
                offset_of!(JSArray, length) as i32,
                new_length,
            );
        }
        CodeAssembler::return_(&raw mut (*this).base.base.base_code_assembler, value);
    }

    pub unsafe fn store_element_with_capacity(
        this: *mut Self,
        receiver: TNode<JSObject>,
        receiver_map: TNode<Map>,
        elements: TNode<FixedArrayBase>,
        elements_kind: TNode<Word32T>,
        index: TNode<IntPtrT>,
        value: TNode<Object>,
        context: TNode<Context>,
        slow: *mut CodeAssemblerLabel,
        update_length: UpdateLength,
    ) {
        if !matches!(update_length, UpdateLength::DontChangeLength) {
            // Check if the length property is writable. The fast check is only
            // supported for fast properties.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_dictionary_map(
                    &raw mut (*this).base.base,
                    receiver_map,
                )),
                slow,
                GotoHint::None,
            );
            // The length property is non-configurable, so it's guaranteed to always
            // be the first property.
            let descriptors = CodeStubAssembler::load_map_descriptors(&raw mut (*this).base.base, receiver_map);
            let details =
                CodeStubAssembler::load_details_by_descriptor_entry_i32(&raw mut (*this).base.base, descriptors, 0);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32_with_mask(
                    &raw mut (*this).base.base,
                    TNode::<Word32T>::from_t_node_uint32_t(details),
                    PropertyDetails::ATTRIBUTES_READ_ONLY_MASK as u32,
                )),
                slow,
                GotoHint::None,
            );
        }
        let header_size: i32 = 7;
        rt::object!(
            check_double_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            check_cow_elements = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let elements_map = CodeStubAssembler::load_map(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_fixed_array_base(elements),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_not_fixed_array_map(
                &raw mut (*this).base.base,
                TNode::<Object>::from_t_node_map(elements_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_943_VALUE.p() }),
            )),
            check_double_elements,
            GotoHint::None,
        );
        // FixedArray backing store -> Smi or object elements.
        let offset = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
            &raw mut (*this).base.base,
            index,
            ElementsKind::PACKED_ELEMENTS,
            header_size,
        );
        if !Self::is_define_keyed_own_in_literal(this) {
            // Check if we're about to overwrite the hole. We can safely do that
            // only if there can be no setters on the prototype chain.
            // If we know that we're storing beyond the previous array length, we
            // can skip the hole check (and always assume the hole).
            {
                rt::object!(
                    hole_check_passed = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                if matches!(update_length, UpdateLength::DontChangeLength) {
                    let element =
                        <CodeAssemblerCheckedNode<Object, false>>::to_object_t_node(&mut CodeAssembler::cast(
                            &raw mut (*this).base.base.base_code_assembler,
                            CodeAssembler::load_machine_type_with_offset(
                                &raw mut (*this).base.base.base_code_assembler,
                                MachineType::AnyTagged(),
                                elements.to_node_ptr(),
                                offset.to_node_ptr(),
                            ),
                            rt::EMPTY.as_ptr(),
                        ));
                    CodeAssembler::goto_if(
                        &raw mut (*this).base.base.base_code_assembler,
                        TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_not_the_hole(
                            &raw mut (*this).base.base,
                            element,
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_714_VALUE.p() }),
                        )),
                        hole_check_passed,
                        GotoHint::None,
                    );
                }
                Self::branch_if_prototypes_may_have_read_only_elements(this, receiver_map, slow, hole_check_passed);
                bind_2!(this, hole_check_passed);
            }
        }
        // Check if the value we're storing matches the elements_kind. Smis
        // can always be stored.
        {
            rt::object!(
                non_smi_value = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::<UnionHeapObject>::from_t_node_object(value),
                )),
                non_smi_value,
                GotoHint::None,
            );
            // If we're about to introduce holes, ensure holey elements.
            if matches!(update_length, UpdateLength::BumpLengthWithGap) {
                Self::try_change_to_holey_map_multi(
                    this,
                    receiver,
                    receiver_map,
                    elements_kind,
                    context,
                    ElementsKind::PACKED_SMI_ELEMENTS,
                    ElementsKind::PACKED_ELEMENTS,
                    slow,
                );
            }
            CodeAssembler::store_no_write_barrier_with_value(
                &raw mut (*this).base.base.base_code_assembler,
                MachineRepresentation::TaggedSigned,
                elements.to_node_ptr(),
                offset.to_node_ptr(),
                value.to_node_ptr(),
            );
            Self::maybe_update_length_and_return(this, receiver, index, value, update_length);
            bind_2!(this, non_smi_value);
        }
        // Check if we already have object elements; just do the store if so.
        {
            rt::object!(
                must_transition = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            const { assert!(ElementsKind::PACKED_SMI_ELEMENTS as i32 == 0) };
            const { assert!(ElementsKind::HOLEY_SMI_ELEMENTS as i32 == 1) };
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeAssembler::int32_less_than_or_equal(
                    &raw mut (*this).base.base.base_code_assembler,
                    elements_kind,
                    TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        ElementsKind::HOLEY_SMI_ELEMENTS as i32,
                    )),
                )),
                must_transition,
                GotoHint::None,
            );
            if matches!(update_length, UpdateLength::BumpLengthWithGap) {
                Self::try_change_to_holey_map(
                    this,
                    receiver,
                    receiver_map,
                    elements_kind,
                    context,
                    ElementsKind::PACKED_ELEMENTS,
                    slow,
                );
            }
            CodeAssembler::store_with_value(
                &raw mut (*this).base.base.base_code_assembler,
                elements.to_node_ptr(),
                offset.to_node_ptr(),
                value.to_node_ptr(),
            );
            Self::maybe_update_length_and_return(this, receiver, index, value, update_length);
            bind_2!(this, must_transition);
        }
        // Transition to the required ElementsKind.
        {
            rt::object!(
                transition_to_double = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                transition_to_object = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    cast_4!(this, value),
                )),
                transition_to_double,
                GotoHint::None,
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_undefined(
                    &raw mut (*this).base.base,
                    value,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1052_VALUE.p() }),
                )),
                transition_to_object,
                GotoHint::None,
            );
            Self::try_rewrite_elements(
                this,
                receiver,
                receiver_map,
                elements,
                native_context,
                ElementsKind::PACKED_SMI_ELEMENTS,
                ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                slow,
            );
            // Reload migrated elements.
            let double_elements = CodeStubAssembler::load_elements(&raw mut (*this).base.base, receiver);
            let double_offset = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
                &raw mut (*this).base.base,
                index,
                ElementsKind::PACKED_DOUBLE_ELEMENTS,
                header_size,
            );
            // Make sure we do not store signalling NaNs into double arrays.
            if CodeAssembler::is64(&raw const (*this).base.base.base_code_assembler) {
                CodeAssembler::store_no_write_barrier_with_value(
                    &raw mut (*this).base.base.base_code_assembler,
                    MachineRepresentation::Word64,
                    double_elements.to_node_ptr(),
                    double_offset.to_node_ptr(),
                    CodeAssembler::uint64_constant(&raw mut (*this).base.base.base_code_assembler, UNDEFINED_NAN_INT64)
                        .to_node_ptr(),
                );
            } else {
                const { assert!(UNDEFINED_NAN_LOWER32 == UNDEFINED_NAN_UPPER32) };
                CodeAssembler::store_no_write_barrier_with_value(
                    &raw mut (*this).base.base.base_code_assembler,
                    MachineRepresentation::Word32,
                    double_elements.to_node_ptr(),
                    double_offset.to_node_ptr(),
                    CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        UNDEFINED_NAN_LOWER32,
                    )
                    .to_node_ptr(),
                );
                CodeAssembler::store_no_write_barrier_with_value(
                    &raw mut (*this).base.base.base_code_assembler,
                    MachineRepresentation::Word32,
                    double_elements.to_node_ptr(),
                    CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base.base_code_assembler,
                        double_offset,
                        CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base.base_code_assembler,
                            INT32_SIZE as isize,
                        ),
                    )
                    .to_node_ptr(),
                    CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        UNDEFINED_NAN_LOWER32,
                    )
                    .to_node_ptr(),
                );
            }
            Self::maybe_update_length_and_return(this, receiver, index, value, update_length);
            bind_2!(this, transition_to_double);
            // If we're adding holes at the end, always transition to a holey
            // elements kind, otherwise try to remain packed.
            let target_kind: ElementsKind = if matches!(update_length, UpdateLength::BumpLengthWithGap) {
                ElementsKind::HOLEY_DOUBLE_ELEMENTS
            } else {
                ElementsKind::PACKED_DOUBLE_ELEMENTS
            };
            Self::try_rewrite_elements(
                this,
                receiver,
                receiver_map,
                elements,
                native_context,
                ElementsKind::PACKED_SMI_ELEMENTS,
                target_kind,
                slow,
            );
            // Reload migrated elements.
            let double_elements = CodeStubAssembler::load_elements(&raw mut (*this).base.base, receiver);
            let double_offset = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
                &raw mut (*this).base.base,
                index,
                ElementsKind::PACKED_DOUBLE_ELEMENTS,
                header_size,
            );
            // Make sure we do not store signalling NaNs into double arrays.
            let mut double_value = CodeAssembler::float64_silence_nan(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_heap_number_value(&raw mut (*this).base.base, cast_4!(this, value)),
            );
            CodeAssembler::store_no_write_barrier_with_value(
                &raw mut (*this).base.base.base_code_assembler,
                MachineRepresentation::Float64,
                double_elements.to_node_ptr(),
                double_offset.to_node_ptr(),
                double_value.to_node_ptr(),
            );
            Self::maybe_update_length_and_return(this, receiver, index, value, update_length);
            bind_2!(this, transition_to_object);
            // If we're adding holes at the end, always transition to a holey
            // elements kind, otherwise try to remain packed.
            let target_kind: ElementsKind = if matches!(update_length, UpdateLength::BumpLengthWithGap) {
                ElementsKind::HOLEY_ELEMENTS
            } else {
                ElementsKind::PACKED_ELEMENTS
            };
            Self::try_rewrite_elements(
                this,
                receiver,
                receiver_map,
                elements,
                native_context,
                ElementsKind::PACKED_SMI_ELEMENTS,
                target_kind,
                slow,
            );
            // The elements backing store didn't change, no reload necessary.
            CodeAssembler::store_with_value(
                &raw mut (*this).base.base.base_code_assembler,
                elements.to_node_ptr(),
                offset.to_node_ptr(),
                value.to_node_ptr(),
            );
            Self::maybe_update_length_and_return(this, receiver, index, value, update_length);
        }
        bind_2!(this, check_double_elements);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_not_fixed_double_array_map(
                &raw mut (*this).base.base,
                TNode::<Object>::from_t_node_map(elements_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_480_VALUE.p() }),
            )),
            check_cow_elements,
            GotoHint::None,
        );
        // FixedDoubleArray backing store -> double elements.
        let offset = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
            &raw mut (*this).base.base,
            index,
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            header_size,
        );
        if !Self::is_define_keyed_own_in_literal(this) {
            // Check if we're about to overwrite the hole. We can safely do that
            // only if there can be no setters on the prototype chain.
            {
                rt::object!(
                    hole_check_passed = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                // If we know that we're storing beyond the previous array length, we
                // can skip the hole check (and always assume the hole).
                if matches!(update_length, UpdateLength::DontChangeLength) {
                    rt::object!(
                        found_hole = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    CodeStubAssembler::load_double_with_undefined_and_hole_check(
                        &raw mut (*this).base.base,
                        TNode::<Object>::from_t_node_fixed_array_base(elements),
                        offset,
                        hole_check_passed,
                        found_hole,
                        MachineType::None_(),
                    );
                    CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, hole_check_passed);
                    bind_2!(this, found_hole);
                }
                Self::branch_if_prototypes_may_have_read_only_elements(this, receiver_map, slow, hole_check_passed);
                bind_2!(this, hole_check_passed);
            }
        }
        // Try to store the value as a double.
        {
            rt::object!(
                non_number_value = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                undefined_value = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            // V8_ENABLE_UNDEFINED_DOUBLE
            let mut double_value = CodeStubAssembler::try_tagged_to_float64(
                &raw mut (*this).base.base,
                value,
                undefined_value,
                non_number_value,
            );
            // Make sure we do not store signalling NaNs into double arrays.
            double_value =
                CodeAssembler::float64_silence_nan(&raw mut (*this).base.base.base_code_assembler, double_value);
            // If we're about to introduce holes, ensure holey elements.
            if matches!(update_length, UpdateLength::BumpLengthWithGap) {
                Self::try_change_to_holey_map(
                    this,
                    receiver,
                    receiver_map,
                    elements_kind,
                    context,
                    ElementsKind::PACKED_DOUBLE_ELEMENTS,
                    slow,
                );
            }
            CodeAssembler::store_no_write_barrier_with_value(
                &raw mut (*this).base.base.base_code_assembler,
                MachineRepresentation::Float64,
                elements.to_node_ptr(),
                offset.to_node_ptr(),
                double_value.to_node_ptr(),
            );
            Self::maybe_update_length_and_return(this, receiver, index, value, update_length);
            // Convert undefined to double value.

            bind_2!(this, undefined_value);
            // If we're about to introduce undefined, ensure holey elements.
            Self::try_change_to_holey_map(
                this,
                receiver,
                receiver_map,
                elements_kind,
                context,
                ElementsKind::PACKED_DOUBLE_ELEMENTS,
                slow,
            );
            if CodeAssembler::is64(&raw const (*this).base.base.base_code_assembler) {
                CodeAssembler::store_no_write_barrier_with_value(
                    &raw mut (*this).base.base.base_code_assembler,
                    MachineRepresentation::Word64,
                    elements.to_node_ptr(),
                    offset.to_node_ptr(),
                    CodeAssembler::uint64_constant(&raw mut (*this).base.base.base_code_assembler, UNDEFINED_NAN_INT64)
                        .to_node_ptr(),
                );
            } else {
                const { assert!(UNDEFINED_NAN_LOWER32 == UNDEFINED_NAN_UPPER32) };
                CodeAssembler::store_no_write_barrier_with_value(
                    &raw mut (*this).base.base.base_code_assembler,
                    MachineRepresentation::Word32,
                    elements.to_node_ptr(),
                    offset.to_node_ptr(),
                    CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        UNDEFINED_NAN_LOWER32,
                    )
                    .to_node_ptr(),
                );
                CodeAssembler::store_no_write_barrier_with_value(
                    &raw mut (*this).base.base.base_code_assembler,
                    MachineRepresentation::Word32,
                    elements.to_node_ptr(),
                    CodeAssembler::int_ptr_add(
                        &raw mut (*this).base.base.base_code_assembler,
                        offset,
                        CodeAssembler::int_ptr_constant(
                            &raw mut (*this).base.base.base_code_assembler,
                            INT32_SIZE as isize,
                        ),
                    )
                    .to_node_ptr(),
                    CodeAssembler::uint32_constant(
                        &raw mut (*this).base.base.base_code_assembler,
                        UNDEFINED_NAN_LOWER32,
                    )
                    .to_node_ptr(),
                );
            }
            Self::maybe_update_length_and_return(this, receiver, index, value, update_length);
            bind_2!(this, non_number_value);
        }
        // Transition to object elements.
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let target_kind: ElementsKind = if matches!(update_length, UpdateLength::BumpLengthWithGap) {
            ElementsKind::HOLEY_ELEMENTS
        } else {
            ElementsKind::PACKED_ELEMENTS
        };
        Self::try_rewrite_elements(
            this,
            receiver,
            receiver_map,
            elements,
            native_context,
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            target_kind,
            slow,
        );
        // Reload migrated elements.
        let fast_elements = CodeStubAssembler::load_elements(&raw mut (*this).base.base, receiver);
        let fast_offset = CodeStubAssembler::element_offset_from_index::<IntPtrT>(
            &raw mut (*this).base.base,
            index,
            ElementsKind::PACKED_ELEMENTS,
            header_size,
        );
        CodeAssembler::store_with_value(
            &raw mut (*this).base.base.base_code_assembler,
            fast_elements.to_node_ptr(),
            fast_offset.to_node_ptr(),
            value.to_node_ptr(),
        );
        Self::maybe_update_length_and_return(this, receiver, index, value, update_length);
        bind_2!(this, check_cow_elements);
        // TODO(jkummerow): Use grow_elements_capacity instead of bailing out.
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, slow);
    }

    pub unsafe fn emit_generic_element_store(
        this: *mut Self,
        receiver: TNode<JSObject>,
        receiver_map: TNode<Map>,
        instance_type: TNode<Uint16T>,
        index: TNode<IntPtrT>,
        value: TNode<Object>,
        context: TNode<Context>,
        slow: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            if_fast = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_in_bounds = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_increment_length_by_one = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_bump_length_with_gap = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_grow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_nonfast = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_typed_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_dictionary = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let elements = CodeStubAssembler::load_elements(&raw mut (*this).base.base, receiver);
        let elements_kind = CodeStubAssembler::load_map_elements_kind(&raw mut (*this).base.base, receiver_map);
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_fast_elements_kind_int32_t(
                &raw mut (*this).base.base,
                elements_kind,
            )),
            if_fast,
            if_nonfast,
            BranchHint::None,
        );
        bind_2!(this, if_fast);
        rt::object!(
            if_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_array_instance_type(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
            )),
            if_array,
            GotoHint::None,
        );
        let capacity = CodeStubAssembler::load_fixed_array_base_length(&raw mut (*this).base.base, elements);
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(index),
                TNode::<WordT>::from_t_node_int_ptr_t(capacity),
            )),
            if_in_bounds,
            if_grow,
            BranchHint::None,
        );
        bind_2!(this, if_array);
        let length = CodeStubAssembler::positive_smi_untag(
            &raw mut (*this).base.base,
            CodeStubAssembler::load_fast_js_array_length(
                &raw mut (*this).base.base,
                <CodeAssemblerCheckedNode<JSObject, true>>::to_js_array_t_node(&mut CodeAssembler::cast_t_node::<
                    JSObject,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_less_than(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(index),
                TNode::<WordT>::from_t_node_int_ptr_t(length),
            )),
            if_in_bounds,
            GotoHint::None,
        );
        let capacity = CodeStubAssembler::load_fixed_array_base_length(&raw mut (*this).base.base, elements);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::uint_ptr_greater_than_or_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(index),
                TNode::<WordT>::from_t_node_int_ptr_t(capacity),
            )),
            if_grow,
            GotoHint::None,
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_int_ptr_t(index),
                TNode::<WordT>::from_t_node_int_ptr_t(length),
            )),
            if_increment_length_by_one,
            if_bump_length_with_gap,
            BranchHint::None,
        );
        bind_2!(this, if_in_bounds);
        Self::store_element_with_capacity(
            this,
            receiver,
            receiver_map,
            elements,
            TNode::<Word32T>::from_t_node_int32_t(elements_kind),
            index,
            value,
            context,
            slow,
            UpdateLength::DontChangeLength,
        );
        bind_2!(this, if_increment_length_by_one);
        Self::store_element_with_capacity(
            this,
            receiver,
            receiver_map,
            elements,
            TNode::<Word32T>::from_t_node_int32_t(elements_kind),
            index,
            value,
            context,
            slow,
            UpdateLength::IncrementLengthByOne,
        );
        bind_2!(this, if_bump_length_with_gap);
        Self::store_element_with_capacity(
            this,
            receiver,
            receiver_map,
            elements,
            TNode::<Word32T>::from_t_node_int32_t(elements_kind),
            index,
            value,
            context,
            slow,
            UpdateLength::BumpLengthWithGap,
        );
        // Out-of-capacity accesses (index >= capacity) jump here. Additionally,
        // an ElementsKind transition might be necessary.
        // The index can also be negative or larger than MAX_ELEMENT_INDEX at this
        // point! Jump to the runtime in that case to convert it to a named property.
        bind_2!(this, if_grow);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"Grow backing store".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_305_VALUE.p() }),
            ),
        );
        // TODO(jkummerow): Support inline backing store growth.
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, slow);
        // Any ElementsKind > LAST_FAST_ELEMENTS_KIND jumps here for further
        // dispatch.
        bind_2!(this, if_nonfast);
        const {
            assert!(
                ElementsKind::LAST_ELEMENTS_KIND as i32
                    == ElementsKind::LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::int32_greater_than_or_equal(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32,
                )),
            )),
            if_typed_array,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeAssembler::word32_equal_word32_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(elements_kind),
                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                    &raw mut (*this).base.base.base_code_assembler,
                    ElementsKind::DICTIONARY_ELEMENTS as i32,
                )),
            )),
            if_dictionary,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, slow);
        bind_2!(this, if_dictionary);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"Dictionary".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1828_VALUE.p() }),
            ),
        );
        // TODO(jkummerow): Support storing to dictionary elements.
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, slow);
        bind_2!(this, if_typed_array);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"Typed array".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_906_VALUE.p() }),
            ),
        );
        // TODO(jkummerow): Support typed arrays. Note: RAB / GSAB backed typed
        // arrays end up here too.
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, slow);
    }

    pub unsafe fn lookup_property_on_prototype_chain(
        this: *mut Self,
        receiver_map: TNode<Map>,
        name: TNode<Name>,
        accessor: *mut CodeAssemblerLabel,
        var_accessor_pair: *mut TypedCodeAssemblerVariable<Object>,
        var_accessor_holder: *mut TypedCodeAssemblerVariable<HeapObject>,
        readonly: *mut CodeAssemblerLabel,
        bailout: *mut CodeAssemblerLabel,
    ) {
        rt::object!(
            ok_to_write = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            var_holder = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            var_holder_map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        TypedCodeAssemblerVariable::<HeapObject>::assign(
            var_holder,
            TNode::<HeapObject>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
                &raw mut (*this).base.base,
                receiver_map,
            )),
        );
        TypedCodeAssemblerVariable::<Map>::assign(
            var_holder_map,
            CodeStubAssembler::load_map(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable::<HeapObject>::value(var_holder),
            ),
        );
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_vars(
                &raw mut (*this).base.base.base_code_assembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin: &[var_holder as *mut CodeAssemblerVariable, var_holder_map as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size: 2
                },
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_);
        bind_2!(this, loop_);
        {
            let holder = TypedCodeAssemblerVariable::<HeapObject>::value(var_holder);
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_heap_object(holder),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1070_VALUE.p() }),
                )),
                ok_to_write,
                GotoHint::None,
            );
            let holder_map = TypedCodeAssemblerVariable::<Map>::value(var_holder_map);
            let instance_type = CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base, holder_map);
            rt::object!(
                next_proto = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            {
                rt::object!(
                    found = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    found_fast = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    found_dict = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    found_global = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    TypedCodeAssemblerVariable<HeapObject>,
                    var_meta_storage = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
                    >(&raw mut (*this).base.base.base_code_assembler)
                );
                rt::object!(
                    TypedCodeAssemblerVariable<IntPtrT>,
                    var_entry = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                    >(&raw mut (*this).base.base.base_code_assembler)
                );
                CodeStubAssembler::try_lookup_property(
                    &raw mut (*this).base.base,
                    holder,
                    holder_map,
                    TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                    name,
                    found_fast,
                    found_dict,
                    found_global,
                    var_meta_storage,
                    var_entry,
                    next_proto,
                    bailout,
                );
                bind_2!(this, found_fast);
                let descriptors = <CodeAssemblerCheckedNode<HeapObject, true>>::to_descriptor_array_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base.base_code_assembler,
                        TypedCodeAssemblerVariable::<HeapObject>::value(var_meta_storage),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let name_index = TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry);
                let details =
                    CodeStubAssembler::load_details_by_key_index(&raw mut (*this).base.base, descriptors, name_index);
                AccessorAssembler::jump_if_data_property(
                    this as *mut AccessorAssembler,
                    details,
                    ok_to_write,
                    readonly,
                );
                // Accessor case.
                // TODO(jkummerow): Implement a trimmed-down
                // LoadAccessorFromFastObject.
                CodeStubAssembler::load_property_from_fast_object_t_node(
                    &raw mut (*this).base.base,
                    holder,
                    holder_map,
                    descriptors,
                    name_index,
                    details,
                    var_accessor_pair,
                );
                TypedCodeAssemblerVariable::<HeapObject>::assign(var_accessor_holder, holder);
                CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, accessor);
                bind_2!(this, found_dict);
                let dictionary = <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_dictionary_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base.base_code_assembler,
                        TypedCodeAssemblerVariable::<HeapObject>::value(var_meta_storage),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let entry = TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry);
                let details = CodeStubAssembler::load_details_by_key_index_container::<
                    NameDictionary,
                    { NameDictionary::ENTRY_DETAILS_INDEX },
                >(&raw mut (*this).base.base, dictionary, entry);
                AccessorAssembler::jump_if_data_property(
                    this as *mut AccessorAssembler,
                    details,
                    ok_to_write,
                    readonly,
                );
                if !accessor.is_null() {
                    // Accessor case.
                    TypedCodeAssemblerVariable::<Object>::assign(
                        var_accessor_pair,
                        CodeStubAssembler::load_value_by_key_index_container::<
                            NameDictionary,
                            { NameDictionary::ENTRY_VALUE_INDEX },
                        >(&raw mut (*this).base.base, dictionary, entry),
                    );
                    TypedCodeAssemblerVariable::<HeapObject>::assign(var_accessor_holder, holder);
                    CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, accessor);
                } else {
                    CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, ok_to_write);
                }
                bind_2!(this, found_global);
                let dictionary = <CodeAssemblerCheckedNode<HeapObject, true>>::to_global_dictionary_t_node(
                    &mut CodeAssembler::cast_t_node::<HeapObject>(
                        &raw mut (*this).base.base.base_code_assembler,
                        TypedCodeAssemblerVariable::<HeapObject>::value(var_meta_storage),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let entry = TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry);
                let property_cell = <CodeAssemblerCheckedNode<Object, true>>::to_property_cell_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeStubAssembler::load_value_by_key_index_container::<
                            GlobalDictionary,
                            { BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_VALUE_INDEX },
                        >(&raw mut (*this).base.base, dictionary, entry),
                        rt::EMPTY.as_ptr(),
                    ),
                );
                let value = CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_property_cell(property_cell),
                    offset_of!(PropertyCell, value) as i32,
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_equal(
                        &raw mut (*this).base.base,
                        TNode::<UnionObject>::from_t_node_object(value),
                        TNode::<UnionObject>::from_t_node_the_hole_read_only(CodeStubAssembler::the_hole_constant(
                            &raw mut (*this).base.base,
                        )),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_387_VALUE.p() }),
                    )),
                    next_proto,
                    GotoHint::None,
                );
                let details = CodeAssembler::unsigned(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::load_and_untag_to_word32_object_field(
                        &raw mut (*this).base.base,
                        TNode::<HeapObject>::from_t_node_property_cell(property_cell),
                        offset_of!(PropertyCell, property_details_raw) as i32,
                    )),
                );
                AccessorAssembler::jump_if_data_property(
                    this as *mut AccessorAssembler,
                    details,
                    ok_to_write,
                    readonly,
                );
                if !accessor.is_null() {
                    // Accessor case.
                    TypedCodeAssemblerVariable::<Object>::assign(var_accessor_pair, value);
                    TypedCodeAssemblerVariable::<HeapObject>::assign(var_accessor_holder, holder);
                    CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, accessor);
                } else {
                    CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, ok_to_write);
                }
            }
            bind_2!(this, next_proto);
            // Bailout if it can be an integer indexed exotic case.
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_typed_array_instance_type(
                    &raw mut (*this).base.base,
                    TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                )),
                bailout,
                GotoHint::None,
            );
            let proto = TNode::<HeapObject>::from_t_node_js_prototype(CodeStubAssembler::load_map_prototype(
                &raw mut (*this).base.base,
                holder_map,
            ));
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_null(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_heap_object(proto),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_151_VALUE.p() }),
                )),
                ok_to_write,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<HeapObject>::assign(var_holder, proto);
            TypedCodeAssemblerVariable::<Map>::assign(
                var_holder_map,
                CodeStubAssembler::load_map(&raw mut (*this).base.base, proto),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_);
        }
        bind_2!(this, ok_to_write);
    }

    pub unsafe fn find_candidate_store_ic_transition_map_handler(
        this: *mut Self,
        map: TNode<Map>,
        name: TNode<Name>,
        slow: *mut CodeAssemblerLabel,
    ) -> TNode<Map> {
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            var_transition_map = TypedCodeAssemblerVariable::<Map>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAP as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            simple_transition = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            transition_array = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            found_handler_candidate = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let maybe_handler = CodeStubAssembler::load_maybe_weak_object_field(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_map(map),
            offset_of!(Map, transitions_or_prototype_info) as i32,
        );
        // Smi -> slow,
        // Cleared weak reference -> slow
        // weak reference -> simple_transition
        // strong reference -> transition_array
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_transition_map_or_array = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        CodeStubAssembler::dispatch_maybe_object(
            &raw mut (*this).base.base,
            maybe_handler,
            slow,
            slow,
            simple_transition,
            transition_array,
            var_transition_map_or_array,
        );
        bind_2!(this, simple_transition);
        TypedCodeAssemblerVariable::<Map>::assign(
            var_transition_map,
            <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TypedCodeAssemblerVariable::<Object>::value(var_transition_map_or_array),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, found_handler_candidate);
        bind_2!(this, transition_array);
        {
            let maybe_handler_map = CodeStubAssembler::load_map(
                &raw mut (*this).base.base,
                cast_4!(this, TypedCodeAssemblerVariable::<Object>::value(var_transition_map_or_array)),
            );
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_transition_array_map(
                    &raw mut (*this).base.base,
                    TNode::<Object>::from_t_node_map(maybe_handler_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_34_VALUE.p() }),
                )),
                slow,
                GotoHint::None,
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(&raw mut (*this).base.base.base_code_assembler)
            );
            rt::object!(
                if_found_candidate = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let transitions = <CodeAssemblerCheckedNode<Object, true>>::to_transition_array_t_node(
                &mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    TypedCodeAssemblerVariable::<Object>::value(var_transition_map_or_array),
                    rt::EMPTY.as_ptr(),
                ),
            );
            CodeStubAssembler::transition_lookup(
                &raw mut (*this).base.base,
                name,
                transitions,
                if_found_candidate,
                var_name_index,
                slow,
            );
            bind_2!(this, if_found_candidate);
            // Given that
            // 1) transitions with the same name are ordered in the transition
            //    array by PropertyKind and then by PropertyAttributes values,
            // 2) Data < Accessor,
            // 3) NONE == 0,
            // 4) properties with private symbol names are guaranteed to be
            //    non-enumerable (so DONT_ENUM bit in attributes is always set),
            // the resulting map of transitioning store if it exists in the
            // transition array is expected to be the first among the transitions
            // with the same name.
            // See TransitionArray::compare_details() for details.
            const { assert!(PropertyKind::Data as i32 == 0) };
            const { assert!(NONE as i32 == 0) };
            let key_to_target_offset =
                (TransitionArray::ENTRY_TARGET_INDEX - TransitionArray::ENTRY_KEY_INDEX) * TAGGED_SIZE;
            TypedCodeAssemblerVariable::<Map>::assign(
                var_transition_map,
                <CodeAssemblerCheckedNode<HeapObject, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeStubAssembler::get_heap_object_assume_weak(
                        &raw mut (*this).base.base,
                        CodeStubAssembler::load_array_element_i32::<TransitionArray, IntPtrT>(
                            &raw mut (*this).base.base,
                            transitions,
                            WeakFixedArray::offset_of_data_start_weak_fixed_array(),
                            TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                            key_to_target_offset,
                        ),
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, found_handler_candidate);
        }
        bind_2!(this, found_handler_candidate);
        TypedCodeAssemblerVariable::<Map>::value(var_transition_map)
    }

    /// If language mode is not provided it is deduced from the feedback slot's
    /// kind.
    pub unsafe fn emit_generic_property_store_exit_point(
        this: *mut Self,
        receiver: TNode<JSReceiver>,
        receiver_map: TNode<Map>,
        instance_type: TNode<Uint16T>,
        p: *const StoreICParameters,
        exit_point: *mut ExitPoint,
        slow: *mut CodeAssemblerLabel,
        maybe_language_mode: Maybe<LanguageMode>,
        use_stub_cache: KeyedStoreGenericAssemblerUseStubCache,
    ) {
        // TODO(rmcilroy) Type as Struct once we use a trimmed down
        // LoadAccessorFromFastObject instead of load_property_from_fast_object.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_accessor_pair = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            var_accessor_holder = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            fast_properties = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            dictionary_properties = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            accessor = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            readonly = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            try_stub_cache = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        let bitfield3 = CodeStubAssembler::load_map_bit_field3(&raw mut (*this).base.base, receiver_map);
        let name = <CodeAssemblerCheckedNode<Object, true>>::to_name_t_node(&mut CodeAssembler::cast_t_node::<Object>(
            &raw mut (*this).base.base.base_code_assembler,
            StoreICParameters::name(p),
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32::<{ BitFieldBool21::MASK_BOOL }>(
                &raw mut (*this).base.base,
                TNode::<Word32T>::from_t_node_uint32_t(bitfield3),
            )),
            dictionary_properties,
            fast_properties,
            BranchHint::None,
        );
        bind_2!(this, fast_properties);
        {
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"fast property store".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1946_VALUE.p() }),
                ),
            );
            let descriptors = CodeStubAssembler::load_map_descriptors(&raw mut (*this).base.base, receiver_map);
            rt::object!(
                descriptor_found = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                lookup_transition = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(&raw mut (*this).base.base.base_code_assembler)
            );
            CodeStubAssembler::descriptor_lookup(
                &raw mut (*this).base.base,
                name,
                descriptors,
                bitfield3,
                if Self::is_any_define_own(this) { slow } else { descriptor_found },
                var_name_index,
                lookup_transition,
            );
            // When dealing with class fields defined with define_keyed_own_ic or
            // define_named_own_ic, use the slow path to check the existing property.
            if !Self::is_any_define_own(this) {
                bind_2!(this, descriptor_found);
                {
                    let name_index = TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index);
                    let details = CodeStubAssembler::load_details_by_key_index(
                        &raw mut (*this).base.base,
                        descriptors,
                        name_index,
                    );
                    rt::object!(
                        data_property = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    AccessorAssembler::jump_if_data_property(
                        this as *mut AccessorAssembler,
                        details,
                        data_property,
                        if Self::should_reconfigure_existing(this) {
                            std::ptr::null_mut::<CodeAssemblerLabel>()
                        } else {
                            readonly
                        },
                    );
                    if Self::should_call_setter(this) {
                        // Accessor case.
                        // TODO(jkummerow): Implement a trimmed-down
                        // LoadAccessorFromFastObject.
                        CodeStubAssembler::load_property_from_fast_object_t_node(
                            &raw mut (*this).base.base,
                            TNode::<HeapObject>::from_t_node_js_receiver(receiver),
                            receiver_map,
                            descriptors,
                            name_index,
                            details,
                            var_accessor_pair,
                        );
                        TypedCodeAssemblerVariable::<HeapObject>::assign(
                            var_accessor_holder,
                            TNode::<HeapObject>::from_t_node_js_receiver(receiver),
                        );
                        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, accessor);
                    } else {
                        // Handle accessor to data property reconfiguration in runtime.
                        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, slow);
                    }
                    bind_2!(this, data_property);
                    CodeStubAssembler::check_for_associated_protector(&raw mut (*this).base.base, name, slow);
                    AccessorAssembler::overwrite_existing_fast_data_property(
                        this as *mut AccessorAssembler,
                        TNode::<HeapObject>::from_t_node_js_receiver(receiver),
                        receiver_map,
                        descriptors,
                        name_index,
                        details,
                        StoreICParameters::value(p),
                        slow,
                        false,
                    );
                    ExitPoint::return_(exit_point, StoreICParameters::value(p));
                }
            }
            bind_2!(this, lookup_transition);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"lookup transition".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1449_VALUE.p() }),
                ),
            );
            CodeStubAssembler::check_for_associated_protector(&raw mut (*this).base.base, name, slow);
            let if_not_found: *mut CodeAssemblerLabel =
                if matches!(use_stub_cache, KeyedStoreGenericAssemblerUseStubCache::UseStubCache) {
                    try_stub_cache
                } else {
                    slow
                };
            let transition_map =
                Self::find_candidate_store_ic_transition_map_handler(this, receiver_map, name, if_not_found);
            // Validate the transition handler candidate and apply the transition.
            let mut flags = StoreTransitionMapFlags::ValidateTransitionHandler;
            if Self::should_check_prototype_validity(this) {
                flags = StoreTransitionMapFlags::store_transition_map_flags(
                    (flags as i32 | StoreTransitionMapFlags::CheckPrototypeValidity as i32) as u32,
                );
            }
            AccessorAssembler::handle_store_ic_transition_map_handler_case(
                this as *mut AccessorAssembler,
                p,
                transition_map,
                slow,
                flags,
            );
            ExitPoint::return_(exit_point, StoreICParameters::value(p));
        }
        bind_2!(this, dictionary_properties);
        {
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"dictionary property store".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1244_VALUE.p() }),
                ),
            );
            // We checked for LAST_CUSTOM_ELEMENTS_RECEIVER before, which rules out
            // seeing global objects here (which would need special handling).

            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(&raw mut (*this).base.base.base_code_assembler)
            );
            rt::object!(
                dictionary_found = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base.base_code_assembler,
                    var_name_index as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                not_found = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base.base_code_assembler,
                    var_name_index as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let properties = <CodeAssemblerCheckedNode<HeapObject, true>>::to_name_dictionary_t_node(
                &mut CodeAssembler::cast_t_node::<HeapObject>(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeStubAssembler::load_slow_properties(&raw mut (*this).base.base, receiver),
                    rt::EMPTY.as_ptr(),
                ),
            );
            // When dealing with class fields defined with define_keyed_own_ic or
            // define_named_own_ic, use the slow path to check the existing property.
            CodeStubAssembler::name_dictionary_lookup::<
                NameDictionary,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
            >(
                &raw mut (*this).base.base,
                properties,
                name,
                if Self::is_any_define_own(this) { slow } else { dictionary_found },
                var_name_index,
                not_found,
                LookupMode::FindExistingOrInsertionIndex,
            );
            if !Self::is_any_define_own(this) {
                bind_2!(this, dictionary_found);
                {
                    rt::object!(
                        check_const = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    rt::object!(
                        overwrite = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    rt::object!(
                        done = CodeAssemblerLabel::construct(
                            &raw mut (*this).base.base.base_code_assembler,
                            CodeAssemblerLabelType::NonDeferred
                        )
                    );
                    let details = CodeStubAssembler::load_details_by_key_index_container::<
                        NameDictionary,
                        { NameDictionary::ENTRY_DETAILS_INDEX },
                    >(
                        &raw mut (*this).base.base,
                        properties,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                    );
                    AccessorAssembler::jump_if_data_property(
                        this as *mut AccessorAssembler,
                        details,
                        check_const,
                        if Self::should_reconfigure_existing(this) {
                            std::ptr::null_mut::<CodeAssemblerLabel>()
                        } else {
                            readonly
                        },
                    );
                    if Self::should_call_setter(this) {
                        // Accessor case.
                        TypedCodeAssemblerVariable::<Object>::assign(
                            var_accessor_pair,
                            CodeStubAssembler::load_value_by_key_index_container::<
                                NameDictionary,
                                { NameDictionary::ENTRY_VALUE_INDEX },
                            >(
                                &raw mut (*this).base.base,
                                properties,
                                TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                            ),
                        );
                        TypedCodeAssemblerVariable::<HeapObject>::assign(
                            var_accessor_holder,
                            TNode::<HeapObject>::from_t_node_js_receiver(receiver),
                        );
                        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, accessor);
                    } else {
                        // We must reconfigure an accessor property to a data property
                        // here, let the runtime take care of that.
                        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, slow);
                    }
                    bind_2!(this, check_const);
                    CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, overwrite);
                    bind_2!(this, overwrite);
                    CodeStubAssembler::check_for_associated_protector(&raw mut (*this).base.base, name, slow);
                    CodeStubAssembler::store_value_by_key_index(
                        &raw mut (*this).base.base,
                        properties,
                        TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index),
                        StoreICParameters::value(p),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                    CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
                    bind_2!(this, done);
                    ExitPoint::return_(exit_point, StoreICParameters::value(p));
                }
            }
            bind_2!(this, not_found);
            {
                // TODO(jkummerow): Also add support to correctly handle integer exotic
                // cases for typed arrays and remove this check here.
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_typed_array_map(
                        &raw mut (*this).base.base,
                        receiver_map,
                    )),
                    slow,
                    GotoHint::None,
                );
                CodeStubAssembler::check_for_associated_protector(&raw mut (*this).base.base, name, slow);
                rt::object!(
                    extensible = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    is_private_symbol = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsPrivateSymbol(
                        &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                        TNode::<HeapObject>::from_t_node_name(name),
                    )),
                    is_private_symbol,
                    GotoHint::None,
                );
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_set_word32::<{ BitFieldBool27::MASK_BOOL }>(
                        &raw mut (*this).base.base,
                        TNode::<Word32T>::from_t_node_uint32_t(bitfield3),
                    )),
                    extensible,
                    slow,
                    BranchHint::None,
                );
                bind_2!(this, is_private_symbol);
                // For private names, we miss to the runtime which will throw.
                // For private symbols, we extend and store an own property.
                CodeAssembler::branch_integral_t(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_any_private_name(
                        &raw mut (*this).base.base,
                        <CodeAssemblerCheckedNode<Name, true>>::to_symbol_t_node(
                            &mut CodeAssembler::cast_t_node::<Name>(
                                &raw mut (*this).base.base.base_code_assembler,
                                name,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    )),
                    slow,
                    extensible,
                    BranchHint::None,
                );
                bind_2!(this, extensible);
                if Self::should_check_prototype(this) {
                    Self::lookup_property_on_prototype_chain(
                        this,
                        receiver_map,
                        name,
                        accessor,
                        var_accessor_pair,
                        var_accessor_holder,
                        if Self::should_reconfigure_existing(this) {
                            std::ptr::null_mut::<CodeAssemblerLabel>()
                        } else {
                            readonly
                        },
                        slow,
                    );
                }
                rt::object!(
                    add_dictionary_property_slow = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                AccessorAssembler::invalidate_validity_cell_if_prototype(
                    this as *mut AccessorAssembler,
                    receiver_map,
                    optional::<TNode<Uint32T>>::from_v_ref(bitfield3),
                );
                AccessorAssembler::update_may_have_interesting_property(
                    this as *mut AccessorAssembler,
                    properties,
                    name,
                );
                CodeStubAssembler::add_to_dictionary(
                    &raw mut (*this).base.base,
                    properties,
                    name,
                    StoreICParameters::value(p),
                    add_dictionary_property_slow,
                    optional::<TNode<IntPtrT>>::from_v(TypedCodeAssemblerVariable::<IntPtrT>::value(var_name_index)),
                );
                ExitPoint::return_(exit_point, StoreICParameters::value(p));
                bind_2!(this, add_dictionary_property_slow);
                ExitPoint::return_call_runtime_t_node_function_id::<UnionHeapNumberBigInt, Name, Object>(
                    exit_point,
                    FunctionId::AddDictionaryProperty,
                    StoreICParameters::context(p),
                    StoreICParameters::receiver(p),
                    name,
                    StoreICParameters::value(p),
                );
            }
        }
        if Self::should_call_setter(this) {
            bind_2!(this, accessor);
            {
                rt::object!(
                    not_callable = CodeAssemblerLabel::construct(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                let accessor_pair = cast_4!(this, TypedCodeAssemblerVariable::<Object>::value(var_accessor_pair));
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(TorqueGeneratedExportedMacrosAssembler::IsAccessorInfo(
                        &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                        accessor_pair,
                    )),
                    slow,
                    GotoHint::None,
                );
                let setter = cast_4!(
                    this,
                    CodeStubAssembler::load_accessor_pair_setter(
                        &raw mut (*this).base.base,
                        <CodeAssemblerCheckedNode<HeapObject, true>>::to_accessor_pair_t_node(
                            &mut CodeAssembler::cast_t_node::<HeapObject>(
                                &raw mut (*this).base.base.base_code_assembler,
                                accessor_pair,
                                rt::EMPTY.as_ptr()
                            )
                        )
                    )
                );
                let setter_map = CodeStubAssembler::load_map(&raw mut (*this).base.base, setter);
                // FunctionTemplateInfo setters are not supported yet.
                CodeAssembler::goto_if(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_function_template_info_map(
                        &raw mut (*this).base.base,
                        TNode::<Object>::from_t_node_map(setter_map),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1131_VALUE.p() }),
                    )),
                    slow,
                    GotoHint::None,
                );
                CodeAssembler::goto_if_not(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_callable_map(
                        &raw mut (*this).base.base,
                        setter_map,
                    )),
                    not_callable,
                    GotoHint::None,
                );
                CodeStubAssembler::call::<HeapObject>(
                    &raw mut (*this).base.base,
                    StoreICParameters::context(p),
                    setter,
                    receiver,
                    StoreICParameters::value(p),
                );
                ExitPoint::return_(exit_point, StoreICParameters::value(p));
                bind_2!(this, not_callable);
                let mut language_mode = LanguageMode::Sloppy;
                if Maybe::<LanguageMode>::to(&raw const maybe_language_mode, &raw mut language_mode) {
                    if matches!(language_mode, LanguageMode::Strict) {
                        ExitPoint::return_call_runtime_t_node_function_id::<Smi, Name, HeapObject>(
                            exit_point,
                            FunctionId::ThrowTypeError,
                            StoreICParameters::context(p),
                            CodeAssembler::smi_constant_message_template(
                                &raw mut (*this).base.base.base_code_assembler,
                                MessageTemplate::NoSetterInCallback,
                            ),
                            name,
                            TypedCodeAssemblerVariable::<HeapObject>::value(var_accessor_holder),
                        );
                    } else {
                        ExitPoint::return_(exit_point, StoreICParameters::value(p));
                    }
                } else {
                    CodeAssembler::call_runtime_t_node_t_node::<Smi, Name, HeapObject>(
                        &raw mut (*this).base.base.base_code_assembler,
                        FunctionId::ThrowTypeErrorIfStrict,
                        TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                        CodeAssembler::smi_constant_message_template(
                            &raw mut (*this).base.base.base_code_assembler,
                            MessageTemplate::NoSetterInCallback,
                        ),
                        name,
                        TypedCodeAssemblerVariable::<HeapObject>::value(var_accessor_holder),
                    );
                    ExitPoint::return_(exit_point, StoreICParameters::value(p));
                }
            }
        }
        if !Self::should_reconfigure_existing(this) && !Self::is_any_define_own(this) {
            bind_2!(this, readonly);
            let mut language_mode = LanguageMode::Sloppy;
            if Maybe::<LanguageMode>::to(&raw const maybe_language_mode, &raw mut language_mode) {
                if matches!(language_mode, LanguageMode::Strict) {
                    let type_ = CodeStubAssembler::typeof_(
                        &raw mut (*this).base.base,
                        TNode::<Object>::from_t_node_js_any(StoreICParameters::receiver(p)),
                        optional::<TNode<UintPtrT>>::new(),
                        optional::<TNode<HeapObject>>::new(),
                    );
                    CodeStubAssembler::throw_type_error_object(
                        &raw mut (*this).base.base,
                        StoreICParameters::context(p),
                        MessageTemplate::StrictReadOnlyProperty,
                        optional::<TNode<Object>>::from_v_6::<TNode<Name>, Name>(name),
                        optional::<TNode<Object>>::from_v_6::<TNode<String>, String>(type_),
                        optional::<TNode<Object>>::from_v_6::<TNode<UnionHeapNumberBigInt>, UnionHeapNumberBigInt>(
                            StoreICParameters::receiver(p),
                        ),
                    );
                } else {
                    ExitPoint::return_(exit_point, StoreICParameters::value(p));
                }
            } else {
                CodeAssembler::call_runtime_t_node::<Smi, Name, String, UnionHeapNumberBigInt, Object>(
                    &raw mut (*this).base.base.base_code_assembler,
                    FunctionId::ThrowTypeErrorIfStrict,
                    TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                    CodeAssembler::smi_constant_message_template(
                        &raw mut (*this).base.base.base_code_assembler,
                        MessageTemplate::StrictReadOnlyProperty,
                    ),
                    name,
                    CodeStubAssembler::typeof_(
                        &raw mut (*this).base.base,
                        TNode::<Object>::from_t_node_js_any(StoreICParameters::receiver(p)),
                        optional::<TNode<UintPtrT>>::new(),
                        optional::<TNode<HeapObject>>::new(),
                    ),
                    StoreICParameters::receiver(p),
                );
                ExitPoint::return_(exit_point, StoreICParameters::value(p));
            }
        }
        if matches!(use_stub_cache, KeyedStoreGenericAssemblerUseStubCache::UseStubCache) {
            bind_2!(this, try_stub_cache);
            // Do megamorphic cache lookup only for Api objects where it definitely
            // pays off.
            CodeAssembler::goto_if_not(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_js_api_object_instance_type(
                    &raw mut (*this).base.base,
                    TNode::<Int32T>::from_t_node_uint16_t(instance_type),
                )),
                slow,
                GotoHint::None,
            );
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"stub cache probe".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_508_VALUE.p() }),
                ),
            );
            rt::object!(
                TypedCodeAssemblerVariable<UnionHeapObject>,
                var_handler = TypedCodeAssemblerVariable::<UnionHeapObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                >(&raw mut (*this).base.base.base_code_assembler)
            );
            rt::object!(
                found_handler = CodeAssemblerLabel::construct_with_merged_variable(
                    &raw mut (*this).base.base.base_code_assembler,
                    var_handler as *mut CodeAssemblerVariable,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                stub_cache_miss = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            AccessorAssembler::try_probe_stub_cache(
                this as *mut AccessorAssembler,
                StoreICParameters::stub_cache(
                    p,
                    CodeAssembler::isolate(&raw const (*this).base.base.base_code_assembler),
                ),
                TNode::<UnionHeapNumberBigInt>::from_t_node_js_receiver(receiver),
                receiver_map,
                name,
                found_handler,
                var_handler,
                stub_cache_miss,
            );
            bind_2!(this, found_handler);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"KeyedStoreGeneric found handler".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_499_VALUE.p() }),
                ),
            );
            AccessorAssembler::handle_store_ic_handler_case(
                this as *mut AccessorAssembler,
                p,
                TypedCodeAssemblerVariable::<UnionHeapObject>::value(var_handler),
                stub_cache_miss,
                ICMode::NonGlobalIC,
                ElementSupport::OnlyProperties,
            );
            bind_2!(this, stub_cache_miss);
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"KeyedStoreGeneric_miss".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_484_VALUE.p() }),
                ),
            );
            CodeAssembler::tail_call_runtime_heap_object_object(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::KeyedStoreIC_Miss,
                TNode::<Object>::from_t_node_context(StoreICParameters::context(p)),
                StoreICParameters::value(p),
                StoreICParameters::slot(p),
                StoreICParameters::vector(p),
                StoreICParameters::receiver(p),
                name,
            );
        }
    }

    /// Helper that is used by the public keyed_store_generic, keyed_store_megamorphic
    /// and store_property.
    /// Helper that is used by the public keyed_store_generic and by store_property.
    pub unsafe fn keyed_store_generic_with_context(
        this: *mut Self,
        context: TNode<Context>,
        receiver_maybe_smi: TNode<UnionHeapNumberBigInt>,
        key: TNode<Object>,
        value: TNode<Object>,
        language_mode: Maybe<LanguageMode>,
        use_stub_cache: KeyedStoreGenericAssemblerUseStubCache,
        slot: TNode<TaggedIndex>,
        maybe_vector: TNode<HeapObject>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(&raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Name>,
            var_unique = TypedCodeAssemblerVariable::<Name>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_NAME as u8 }>(
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        rt::object!(
            if_index = CodeAssemblerLabel::construct_with_merged_variable(
                &raw mut (*this).base.base.base_code_assembler,
                var_index as *mut CodeAssemblerVariable,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_unique_name = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            not_internalized = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            slow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_js_any(receiver_maybe_smi),
            )),
            slow,
            GotoHint::None,
        );
        let receiver = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_any_not_smi_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base_code_assembler,
                receiver_maybe_smi,
                rt::EMPTY.as_ptr(),
            ),
        );
        let receiver_map = CodeStubAssembler::load_map(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_any_not_smi(receiver),
        );
        let instance_type = CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base, receiver_map);
        // Receivers requiring non-standard element accesses (interceptors, access
        // checks, strings and string wrappers, proxies) are handled in the runtime.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_custom_elements_receiver_instance_type(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
            )),
            slow,
            GotoHint::None,
        );
        CodeStubAssembler::try_to_name(
            &raw mut (*this).base.base,
            key,
            if_index,
            var_index,
            if_unique_name,
            var_unique,
            slow,
            not_internalized,
        );
        bind_2!(this, if_index);
        CodeAssembler::comment_message_with_source_location(
            &raw mut (*this).base.base.base_code_assembler,
            MessageWithSourceLocation::new(
                c"integer index".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_800_VALUE.p() }),
            ),
        );
        Self::emit_generic_element_store(
            this,
            <CodeAssemblerCheckedNode<UnionBigInt_2, true>>::to_js_object_t_node(&mut CodeAssembler::cast_t_node::<
                UnionBigInt_2,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
            receiver_map,
            instance_type,
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
            value,
            context,
            slow,
        );
        bind_2!(this, if_unique_name);
        {
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"key is unique name".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_732_VALUE.p() }),
                ),
            );
            let p = AccessorAssembler::make_store_ic_parameters_js_any_not_smi(
                this as *mut AccessorAssembler,
                context,
                receiver,
                receiver_map,
                TNode::<Object>::from_t_node_name(TypedCodeAssemblerVariable::<Name>::value(var_unique)),
                value,
                optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
                slot,
                maybe_vector,
                StoreICMode::Default,
            );
            rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(&raw mut (*this).base.base));
            Self::emit_generic_property_store_exit_point(
                this,
                <CodeAssemblerCheckedNode<UnionBigInt_2, true>>::to_js_receiver_t_node(
                    &mut CodeAssembler::cast_t_node::<UnionBigInt_2>(
                        &raw mut (*this).base.base.base_code_assembler,
                        receiver,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
                receiver_map,
                instance_type,
                &raw const p,
                &raw mut direct_exit,
                slow,
                language_mode,
                use_stub_cache,
            );
        }
        bind_2!(this, not_internalized);
        if FlagValues::INTERNALIZE_ON_THE_FLY.to_bool() {
            CodeStubAssembler::try_internalize_string(
                &raw mut (*this).base.base,
                <CodeAssemblerCheckedNode<Object, true>>::to_string_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                    &raw mut (*this).base.base.base_code_assembler,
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
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, slow);
        }
        bind_2!(this, slow);
        if Self::is_set(this) || Self::is_define_named_own(this) {
            // The define_named_own_ic hacky reuse should never reach here.
            CodeAssembler::comment_message_with_source_location(
                &raw mut (*this).base.base.base_code_assembler,
                MessageWithSourceLocation::new(
                    c"KeyedStoreGeneric_slow".as_ptr(),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1800_VALUE.p() }),
                ),
            );
            CodeAssembler::tail_call_runtime_object_object_2::<UnionBigInt_2>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::SetKeyedProperty,
                TNode::<Object>::from_t_node_context(context),
                receiver,
                key,
                value,
            );
        } else if Self::is_define_keyed_own(this) {
            CodeAssembler::tail_call_runtime_object_object_2::<UnionBigInt_2>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::DefineObjectOwnProperty,
                TNode::<Object>::from_t_node_context(context),
                receiver,
                key,
                value,
            );
        } else {
            let flags = CodeAssembler::smi_constant_define_keyed_own_property_in_literal_flag(
                &raw mut (*this).base.base.base_code_assembler,
                DefineKeyedOwnPropertyInLiteralFlag::NoFlags,
            );
            let invalid_slot = CodeAssembler::tagged_index_constant(
                &raw mut (*this).base.base.base_code_assembler,
                FeedbackSlot::invalid().to_int() as isize,
            );
            CodeAssembler::tail_call_runtime_object_t_node_2::<UnionBigInt_2, Smi, ReadOnly<Undefined>, TaggedIndex>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::DefineKeyedOwnPropertyInLiteral,
                TNode::<Object>::from_t_node_context(context),
                receiver,
                key,
                value,
                flags,
                CodeStubAssembler::undefined_constant(&raw mut (*this).base.base),
                invalid_slot,
            );
        }
    }

    pub unsafe fn keyed_store_generic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base.base_code_assembler,
            StoreNoFeedbackDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_426_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base.base_code_assembler,
            StoreNoFeedbackDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1998_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base.base_code_assembler,
            StoreNoFeedbackDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_161_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base.base_code_assembler,
            StoreNoFeedbackDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1100_VALUE.p() }),
        );
        Self::keyed_store_generic_with_context(
            this,
            context,
            receiver,
            name,
            value,
            nothing(),
            KeyedStoreGenericAssemblerUseStubCache::DontUseStubCache,
            TNode::<TaggedIndex>::new(),
            TNode::<HeapObject>::new(),
        );
    }

    pub unsafe fn keyed_store_megamorphic(this: *mut Self) {
        let receiver = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_941_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_914_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_790_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1318_VALUE.p() }),
        );
        let slot = CodeAssembler::parameter_tagged_index(
            &raw mut (*this).base.base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_451_VALUE.p() }),
        );
        let maybe_vector = CodeAssembler::parameter_heap_object(
            &raw mut (*this).base.base.base_code_assembler,
            StoreWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2008_VALUE.p() }),
        );
        Self::keyed_store_generic_with_context(
            this,
            context,
            receiver,
            name,
            value,
            nothing(),
            KeyedStoreGenericAssemblerUseStubCache::UseStubCache,
            slot,
            maybe_vector,
        );
    }

    /// This does [[Set]] or [[create_data_property]] but it's more generic than
    /// the above. It is essentially the same as "KeyedStoreGeneric" but does not
    /// use feedback slot and uses a hardcoded LanguageMode instead of trying
    /// to deduce it from the feedback slot's kind.
    pub unsafe fn store_property(
        this: *mut Self,
        context: TNode<Context>,
        receiver: TNode<UnionHeapNumberBigInt>,
        key: TNode<Object>,
        value: TNode<Object>,
        language_mode: LanguageMode,
    ) {
        Self::keyed_store_generic_with_context(
            this,
            context,
            receiver,
            key,
            value,
            just::<LanguageMode>(language_mode),
            KeyedStoreGenericAssemblerUseStubCache::DontUseStubCache,
            TNode::<TaggedIndex>::new(),
            TNode::<HeapObject>::new(),
        );
    }

    pub unsafe fn store_ic_no_feedback(this: *mut Self) {
        let receiver_maybe_smi = CodeAssembler::parameter_js_any(
            &raw mut (*this).base.base.base_code_assembler,
            StoreNoFeedbackDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_944_VALUE.p() }),
        );
        let name = CodeAssembler::parameter_object(
            &raw mut (*this).base.base.base_code_assembler,
            StoreNoFeedbackDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_190_VALUE.p() }),
        );
        let value = CodeAssembler::parameter_object(
            &raw mut (*this).base.base.base_code_assembler,
            StoreNoFeedbackDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1408_VALUE.p() }),
        );
        let context = CodeAssembler::parameter_context(
            &raw mut (*this).base.base.base_code_assembler,
            StoreNoFeedbackDescriptorParameterIndices::Context as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_633_VALUE.p() }),
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::object!(
            store_property = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_js_any(receiver_maybe_smi),
            )),
            miss,
            GotoHint::None,
        );
        let receiver = <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_js_any_not_smi_t_node(
            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                &raw mut (*this).base.base.base_code_assembler,
                receiver_maybe_smi,
                rt::EMPTY.as_ptr(),
            ),
        );
        let receiver_map = CodeStubAssembler::load_map(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_any_not_smi(receiver),
        );
        let instance_type = CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base, receiver_map);
        // Receivers requiring non-standard element accesses (interceptors, access
        // checks, strings and string wrappers, proxies) are handled in the runtime.
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_special_receiver_instance_type(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(instance_type),
            )),
            miss,
            GotoHint::None,
        );
        // Using KeyedStoreGenericAssembler for named stores is a hack (see
        // DefineNamedOwnICNoFeedbackGenerator::Generate). For the "no feedback"
        // case, using DefineNamedOwn is fine below.
        let p = AccessorAssembler::make_store_ic_parameters_js_any_not_smi(
            this as *mut AccessorAssembler,
            context,
            receiver,
            receiver_map,
            name,
            value,
            optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
            TNode::<TaggedIndex>::new(),
            TNode::<HeapObject>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
            if Self::is_define_named_own(this) { StoreICMode::DefineNamedOwn } else { StoreICMode::Default },
        );
        Self::emit_generic_property_store(
            this,
            <CodeAssemblerCheckedNode<UnionBigInt_2, true>>::to_js_receiver_t_node(&mut CodeAssembler::cast_t_node::<
                UnionBigInt_2,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
            receiver_map,
            instance_type,
            &raw const p,
            miss,
        );
        bind_2!(this, miss);
        let runtime: FunctionId =
            if Self::is_define_named_own(this) { FunctionId::DefineNamedOwnIC_Miss } else { FunctionId::StoreIC_Miss };
        let slot = CodeAssembler::tagged_index_constant(
            &raw mut (*this).base.base.base_code_assembler,
            FeedbackSlot::invalid().to_int() as isize,
        );
        CodeAssembler::tail_call_runtime_t_node_object_2::<TaggedIndex, ReadOnly<Undefined>, UnionHeapNumberBigInt>(
            &raw mut (*this).base.base.base_code_assembler,
            runtime,
            TNode::<Object>::from_t_node_context(context),
            value,
            slot,
            CodeStubAssembler::undefined_constant(&raw mut (*this).base.base),
            receiver_maybe_smi,
            name,
        );
    }

    /// Generates code for [[Set]] or [[create_data_property]] operation,
    /// the |unique_name| is supposed to be unique otherwise this code will
    /// always go to runtime.
    pub unsafe fn store_property_js_receiver(
        this: *mut Self,
        context: TNode<Context>,
        receiver: TNode<JSReceiver>,
        is_simple_receiver: TNode<BoolT>,
        unique_name: TNode<Name>,
        value: TNode<Object>,
        language_mode: LanguageMode,
    ) {
        let receiver_map = CodeStubAssembler::load_map(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::from_t_node_js_receiver(receiver),
        );
        let p = AccessorAssembler::make_store_ic_parameters_js_any_not_smi(
            this as *mut AccessorAssembler,
            context,
            TNode::<UnionBigInt_2>::from_t_node_js_receiver(receiver),
            receiver_map,
            TNode::<Object>::from_t_node_name(unique_name),
            value,
            optional::<TNode<Smi>>::from_nullopt_t(NULLOPT),
            TNode::<TaggedIndex>::new(),
            TNode::<HeapObject>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                &raw mut (*this).base.base,
            )),
            StoreICMode::Default,
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            slow = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        rt::scoped!(
            ExitPoint,
            exit_point = {
                rt::temp!(t, function_95);
                function_95::construct::<StorePropertyClosure>(t.p(), StorePropertyClosure { this_: this, done });
                ExitPoint::with_indirect_return_handler(&raw mut (*this).base.base, t.live())
            }
        );
        CodeAssembler::goto_if_not(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(is_simple_receiver),
            slow,
            GotoHint::None,
        );
        let instance_type = CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base, receiver_map);
        Self::emit_generic_property_store_exit_point(
            this,
            receiver,
            receiver_map,
            instance_type,
            &raw const p,
            &raw mut exit_point,
            slow,
            just::<LanguageMode>(language_mode),
            KeyedStoreGenericAssemblerUseStubCache::DontUseStubCache,
        );
        bind_2!(this, slow);
        if Self::is_define_keyed_own_in_literal(this) {
            let flags = CodeAssembler::smi_constant_define_keyed_own_property_in_literal_flag(
                &raw mut (*this).base.base.base_code_assembler,
                DefineKeyedOwnPropertyInLiteralFlag::NoFlags,
            );
            let slot = CodeAssembler::tagged_index_constant(
                &raw mut (*this).base.base.base_code_assembler,
                FeedbackSlot::invalid().to_int() as isize,
            );
            CodeAssembler::call_runtime_js_receiver(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::DefineKeyedOwnPropertyInLiteral,
                TNode::<Object>::from_t_node_context(context),
                receiver,
                unique_name,
                value,
                flags,
                StoreICParameters::vector(&raw const p),
                slot,
            );
        } else {
            CodeAssembler::call_runtime_object_t_node::<JSReceiver, Name>(
                &raw mut (*this).base.base.base_code_assembler,
                FunctionId::SetKeyedProperty,
                TNode::<Object>::from_t_node_context(context),
                receiver,
                unique_name,
                value,
            );
        }
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, done);
        bind_2!(this, done);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorePropertyClosure {
    pub this_: *mut KeyedStoreGenericAssembler,
    pub done: *mut CodeAssemblerLabel,
}

impl StorePropertyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, result: TNode<Object>) {
        CodeAssembler::goto(&raw mut (*(*this).this_).base.base.base_code_assembler, (*this).done);
    }
}

impl Call<TNode<Object>, ()> for StorePropertyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, result: TNode<Object>) { StorePropertyClosure::call(this, result) }
}
