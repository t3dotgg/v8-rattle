// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/keyed-store-generic.cc, src/ic/keyed-store-generic.h

use crate::include::v8_maybe::{Maybe, just_copy, nothing};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::source_location::source_location;
use crate::src::base::bit_field::BitField;
use crate::src::builtins::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_1091_VALUE, SOURCE_LOCATION_IMPL_1136_VALUE, SOURCE_LOCATION_IMPL_1138_VALUE,
    SOURCE_LOCATION_IMPL_1146_VALUE, SOURCE_LOCATION_IMPL_1197_VALUE, SOURCE_LOCATION_IMPL_1264_VALUE,
    SOURCE_LOCATION_IMPL_1265_VALUE, SOURCE_LOCATION_IMPL_1304_VALUE, SOURCE_LOCATION_IMPL_1354_VALUE,
    SOURCE_LOCATION_IMPL_1358_VALUE, SOURCE_LOCATION_IMPL_1374_VALUE, SOURCE_LOCATION_IMPL_1398_VALUE,
    SOURCE_LOCATION_IMPL_1415_VALUE, SOURCE_LOCATION_IMPL_1525_VALUE, SOURCE_LOCATION_IMPL_1635_VALUE,
    SOURCE_LOCATION_IMPL_1715_VALUE, SOURCE_LOCATION_IMPL_1784_VALUE, SOURCE_LOCATION_IMPL_1839_VALUE,
    SOURCE_LOCATION_IMPL_1851_VALUE, SOURCE_LOCATION_IMPL_2091_VALUE, SOURCE_LOCATION_IMPL_329_VALUE,
    SOURCE_LOCATION_IMPL_366_VALUE, SOURCE_LOCATION_IMPL_393_VALUE, SOURCE_LOCATION_IMPL_451_VALUE,
    SOURCE_LOCATION_IMPL_459_VALUE, SOURCE_LOCATION_IMPL_470_VALUE, SOURCE_LOCATION_IMPL_509_VALUE,
    SOURCE_LOCATION_IMPL_511_VALUE, SOURCE_LOCATION_IMPL_564_VALUE, SOURCE_LOCATION_IMPL_611_VALUE,
    SOURCE_LOCATION_IMPL_653_VALUE, SOURCE_LOCATION_IMPL_742_VALUE, SOURCE_LOCATION_IMPL_74_VALUE,
    SOURCE_LOCATION_IMPL_793_VALUE, SOURCE_LOCATION_IMPL_826_VALUE, SOURCE_LOCATION_IMPL_849_VALUE,
    SOURCE_LOCATION_IMPL_91_VALUE, SOURCE_LOCATION_IMPL_940_VALUE, SOURCE_LOCATION_IMPL_982_VALUE,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT, PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T,
    PHI_MACHINE_REPRESENTATION_OF_MAP, PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT, PHI_MACHINE_REPRESENTATION_OF_NAME,
};
use crate::src::codegen::code_stub_assembler::LookupMode;
use crate::src::codegen::interface_descriptors::{
    StoreNoFeedbackDescriptorParameterIndices, StoreWithVectorDescriptorParameterIndices,
};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{
    BoolT, IntPtrT, MachineRepresentationOf, MachineTypeOfUnion, PHI_MACHINE_REPRESENTATION_OF_OBJECT, TNode, Uint16T,
    Word32T,
};
use crate::src::common::globals::{
    BranchHint, DefineKeyedOwnPropertyInLiteralFlag, GotoHint, INT32_SIZE, LanguageMode, TAGGED_SIZE,
    UNDEFINED_NAN_INT64, UNDEFINED_NAN_LOWER32, UNDEFINED_NAN_UPPER32,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::compiler::code_assembler::{
    CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerState, MessageWithSourceLocation,
    TypedCodeAssemblerVariable, cast,
};
use crate::src::flags::flags::FlagValues;
use crate::src::ic::accessor_assembler::{
    AccessorAssembler, ElementSupport, ExitPoint, ICMode, StoreICMode, StoreICParameters, StoreTransitionMapFlags,
};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    BaseNameDictionary, GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape,
};
use crate::src::objects::elements_kind::{ElementsKind, get_holey_elements_kind};
use crate::src::objects::fixed_array::{FixedArray, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{NONE, PropertyDetails, PropertyKind};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged_index::TaggedIndex;
use crate::src::objects::transitions::TransitionArray;
use crate::src::objects::union::{JSAny, JSAnyNotSmi, MaybeObject};
use crate::src::runtime::runtime::FunctionId;
use crate::src::utils::utils::FeedbackSlot;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::codegen::code_stub_assembler::CodeStubAssembler};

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

rt::derives!(KeyedStoreGenericAssembler, base: AccessorAssembler);

impl KeyedStoreGenericAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { AccessorAssembler::destroy(self); }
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
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>, mode: StoreMode) {
        AccessorAssembler::construct(self, state);
        self.m().mode = mode;
    }

    #[inline]
    pub unsafe fn emit_generic_property_store(
        &self,
        receiver: TNode<JSReceiver>,
        receiver_map: TNode<Map>,
        instance_type: TNode<Uint16T>,
        p: Ptr<StoreICParameters>,
        slow: Ptr<CodeAssemblerLabel>,
    ) {
        rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.base.base.p()));
        self.emit_generic_property_store_exit_point(
            receiver,
            receiver_map,
            instance_type,
            p,
            direct_exit.p(),
            slow,
            nothing::<LanguageMode>(),
            KeyedStoreGenericAssemblerUseStubCache::DontUseStubCache,
        );
    }

    #[inline]
    pub unsafe fn is_set(&self) -> bool { matches!(self.mode, StoreMode::Set) }

    #[inline]
    pub unsafe fn is_define_keyed_own_in_literal(&self) -> bool {
        matches!(self.mode, StoreMode::DefineKeyedOwnInLiteral)
    }

    #[inline]
    pub unsafe fn is_define_named_own(&self) -> bool { matches!(self.mode, StoreMode::DefineNamedOwn) }

    #[inline]
    pub unsafe fn is_define_keyed_own(&self) -> bool { matches!(self.mode, StoreMode::DefineKeyedOwn) }

    #[inline]
    pub unsafe fn is_any_define_own(&self) -> bool { self.is_define_named_own() || self.is_define_keyed_own() }

    #[inline]
    pub unsafe fn should_check_prototype(&self) -> bool { self.is_set() }

    #[inline]
    pub unsafe fn should_reconfigure_existing(&self) -> bool { self.is_define_keyed_own_in_literal() }

    #[inline]
    pub unsafe fn should_call_setter(&self) -> bool { self.is_set() }

    #[inline]
    pub unsafe fn should_check_prototype_validity(&self) -> bool {
        // We don't do this for "in-literal" stores, because it is impossible for
        // the target object to be a "prototype".
        // We don't need the prototype validity check for "own" stores, because
        // we don't care about the prototype chain.
        // Thus, we need the prototype check only for ordinary stores.
        rt::dcheck!(
            !!self.is_set()
                || (self.is_define_keyed_own_in_literal() || self.is_define_named_own() || self.is_define_keyed_own())
        );
        self.is_set()
    }
}

impl rt::Destroy for KeyedStoreGenericAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut KeyedStoreGenericAssembler) { KeyedStoreGenericAssembler::destroy(&*this) }
}

impl KeyedStoreMegamorphicGenerator {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>) {
        rt::object!(assembler = KeyedStoreGenericAssembler::construct(state, StoreMode::Set));
        assembler.keyed_store_megamorphic();
    }
}

impl KeyedStoreGenericGenerator {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>) {
        rt::object!(assembler = KeyedStoreGenericAssembler::construct(state, StoreMode::Set));
        assembler.keyed_store_generic();
    }
}

impl DefineKeyedOwnGenericGenerator {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>) {
        rt::object!(assembler = KeyedStoreGenericAssembler::construct(state, StoreMode::DefineKeyedOwn));
        assembler.keyed_store_generic();
    }
}

impl StoreICNoFeedbackGenerator {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>) {
        rt::object!(assembler = KeyedStoreGenericAssembler::construct(state, StoreMode::Set));
        assembler.store_ic_no_feedback();
    }
}

impl DefineNamedOwnICNoFeedbackGenerator {
    pub unsafe fn generate(state: Ptr<CodeAssemblerState>) {
        // TODO(v8:12548): it's a hack to reuse KeyedStoreGenericAssembler for
        // define_named_own_ic, we should separate it out.
        rt::object!(assembler = KeyedStoreGenericAssembler::construct(state, StoreMode::DefineNamedOwn));
        assembler.store_ic_no_feedback();
    }
}

impl KeyedStoreGenericGenerator {
    /// Building block for fast path of Object.assign implementation.
    pub unsafe fn set_property_js_receiver(
        state: Ptr<CodeAssemblerState>,
        context: TNode<Context>,
        receiver: TNode<JSReceiver>,
        is_simple_receiver: TNode<BoolT>,
        name: TNode<Name>,
        value: TNode<Object>,
        language_mode: LanguageMode,
    ) {
        rt::object!(assembler = KeyedStoreGenericAssembler::construct(state, StoreMode::Set));
        assembler.store_property_js_receiver(context, receiver, is_simple_receiver, name, value, language_mode);
    }

    /// Same as above but more generic. I.e. the receiver can by anything and the
    /// key does not have to be unique. Essentially the same as keyed_store_generic.
    pub unsafe fn set_property(
        state: Ptr<CodeAssemblerState>,
        context: TNode<Context>,
        receiver: TNode<JSAny>,
        key: TNode<Object>,
        value: TNode<Object>,
        language_mode: LanguageMode,
    ) {
        rt::object!(assembler = KeyedStoreGenericAssembler::construct(state, StoreMode::Set));
        assembler.store_property(context, receiver, key, value, language_mode);
    }

    pub unsafe fn create_data_property(
        state: Ptr<CodeAssemblerState>,
        context: TNode<Context>,
        receiver: TNode<JSObject>,
        key: TNode<Object>,
        value: TNode<Object>,
    ) {
        rt::object!(assembler = KeyedStoreGenericAssembler::construct(state, StoreMode::DefineKeyedOwnInLiteral));
        assembler.store_property(context, TNode::from_t_node_js_object(receiver), key, value, LanguageMode::Strict);
    }
}

impl KeyedStoreGenericAssembler {
    pub unsafe fn branch_if_prototypes_may_have_read_only_elements(
        &self,
        receiver_map: TNode<Map>,
        maybe_read_only_elements: Ptr<CodeAssemblerLabel>,
        only_fast_writable_elements: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            var_map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                self.base_code_assembler.p()
            )
        );
        var_map.assign(receiver_map);
        rt::object!(
            loop_body = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_map.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        self.goto(loop_body);
        self.bind(loop_body);
        let map = var_map.value();
        let prototype = TNode::<HeapObject>::from_t_node_js_prototype(self.load_map_prototype(map));
        self.goto_if(
            TNode::from_t_node(self.is_null(
                TNode::from_t_node_heap_object(prototype),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_742_VALUE.p() }),
            )),
            only_fast_writable_elements,
            GotoHint::None,
        );
        let prototype_map = self.load_map(prototype);
        var_map.assign(prototype_map);
        let instance_type = self.load_map_instance_type(prototype_map);
        self.goto_if(
            TNode::from_t_node(
                self.is_custom_elements_receiver_instance_type(TNode::from_t_node_uint16_t(instance_type)),
            ),
            maybe_read_only_elements,
            GotoHint::None,
        );
        let elements_kind = self.load_map_elements_kind(prototype_map);
        self.goto_if(
            TNode::from_t_node(self.is_fast_or_non_extensible_or_sealed_elements_kind(elements_kind)),
            loop_body,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::NO_ELEMENTS as i32)),
            )),
            loop_body,
            GotoHint::None,
        );
        self.goto(maybe_read_only_elements);
    }

    pub unsafe fn try_rewrite_elements(
        &self,
        receiver: TNode<JSObject>,
        receiver_map: TNode<Map>,
        elements: TNode<FixedArrayBase>,
        native_context: TNode<NativeContext>,
        from_kind: ElementsKind,
        to_kind: ElementsKind,
        bailout: Ptr<CodeAssemblerLabel>,
    ) {
        rt::dcheck!(CodeStubAssembler::is_fast_packed_elements_kind(self, from_kind));
        let holey_from_kind = get_holey_elements_kind(from_kind);
        let holey_to_kind = get_holey_elements_kind(to_kind);
        if AllocationSite::should_track_with_to(from_kind, to_kind) {
            self.trap_allocation_site_in_cache(receiver, bailout);
        }
        rt::object!(
            perform_transition =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            check_holey_map =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            var_target_map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                self.base_code_assembler.p()
            )
        );
        // Check if the receiver has the default |from_kind| map.
        let packed_map = self.load_js_array_elements_map_elements_kind(from_kind, native_context);
        self.goto_if(
            TNode::from_t_node(self.tagged_not_equal(
                TNode::from_t_node_map(receiver_map),
                TNode::from_t_node_map(packed_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1146_VALUE.p() }),
            )),
            check_holey_map,
            GotoHint::None,
        );
        var_target_map.assign(cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                Context::array_map_index(to_kind)
            ),
            Object,
            Map
        ));
        self.goto(perform_transition);
        // Check if the receiver has the default |holey_from_kind| map.
        self.bind(check_holey_map);
        let holey_map = self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
            TNode::from_t_node_native_context(native_context),
            Context::array_map_index(holey_from_kind),
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_not_equal(
                TNode::from_t_node_map(receiver_map),
                TNode::from_t_node_object(holey_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_826_VALUE.p() }),
            )),
            bailout,
            GotoHint::None,
        );
        var_target_map.assign(cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                Context::array_map_index(holey_to_kind)
            ),
            Object,
            Map
        ));
        self.goto(perform_transition);
        // Found a supported transition target map, perform the transition!
        self.bind(perform_transition);
        if self.is_double_elements_kind(from_kind) != self.is_double_elements_kind(to_kind) {
            let capacity = self.load_fixed_array_base_length(elements);
            self.grow_elements_capacity(
                TNode::from_t_node_js_object(receiver),
                elements,
                from_kind,
                to_kind,
                capacity,
                capacity,
                bailout,
            );
        }
        self.store_map(TNode::from_t_node_js_object(receiver), var_target_map.value());
    }

    pub unsafe fn try_change_to_holey_map_helper(
        &self,
        receiver: TNode<JSObject>,
        receiver_map: TNode<Map>,
        native_context: TNode<NativeContext>,
        packed_kind: ElementsKind,
        holey_kind: ElementsKind,
        done: Ptr<CodeAssemblerLabel>,
        map_mismatch: Ptr<CodeAssemblerLabel>,
        bailout: Ptr<CodeAssemblerLabel>,
    ) {
        let packed_map = self.load_js_array_elements_map_elements_kind(packed_kind, native_context);
        self.goto_if(
            TNode::from_t_node(self.tagged_not_equal(
                TNode::from_t_node_map(receiver_map),
                TNode::from_t_node_map(packed_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_849_VALUE.p() }),
            )),
            map_mismatch,
            GotoHint::None,
        );
        if AllocationSite::should_track_with_to(packed_kind, holey_kind) {
            self.trap_allocation_site_in_cache(receiver, bailout);
        }
        let holey_map = cast!(
            self,
            self.base_torque_generated_exported_macros_assembler.LoadContextElementNoCell_3(
                TNode::from_t_node_native_context(native_context),
                Context::array_map_index(holey_kind)
            ),
            Object,
            Map
        );
        self.store_map(TNode::from_t_node_js_object(receiver), holey_map);
        self.goto(done);
    }

    pub unsafe fn try_change_to_holey_map(
        &self,
        receiver: TNode<JSObject>,
        receiver_map: TNode<Map>,
        current_elements_kind: TNode<Word32T>,
        context: TNode<Context>,
        packed_kind: ElementsKind,
        bailout: Ptr<CodeAssemblerLabel>,
    ) {
        let holey_kind = get_holey_elements_kind(packed_kind);
        rt::object!(
            already_holey =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                current_elements_kind,
                TNode::from_t_node_int32_t(self.int32_constant(holey_kind as i32)),
            )),
            already_holey,
            GotoHint::None,
        );
        let native_context = self.load_native_context(context);
        self.try_change_to_holey_map_helper(
            receiver,
            receiver_map,
            native_context,
            packed_kind,
            holey_kind,
            already_holey,
            bailout,
            bailout,
        );
        self.bind(already_holey);
    }

    pub unsafe fn try_change_to_holey_map_multi(
        &self,
        receiver: TNode<JSObject>,
        receiver_map: TNode<Map>,
        current_elements_kind: TNode<Word32T>,
        context: TNode<Context>,
        packed_kind: ElementsKind,
        packed_kind_2: ElementsKind,
        bailout: Ptr<CodeAssemblerLabel>,
    ) {
        let holey_kind = get_holey_elements_kind(packed_kind);
        let holey_kind_2 = get_holey_elements_kind(packed_kind_2);
        rt::object!(
            already_holey =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            check_other_kind =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                current_elements_kind,
                TNode::from_t_node_int32_t(self.int32_constant(holey_kind as i32)),
            )),
            already_holey,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                current_elements_kind,
                TNode::from_t_node_int32_t(self.int32_constant(holey_kind_2 as i32)),
            )),
            already_holey,
            GotoHint::None,
        );
        let native_context = self.load_native_context(context);
        self.try_change_to_holey_map_helper(
            receiver,
            receiver_map,
            native_context,
            packed_kind,
            holey_kind,
            already_holey,
            check_other_kind,
            bailout,
        );
        self.bind(check_other_kind);
        self.try_change_to_holey_map_helper(
            receiver,
            receiver_map,
            native_context,
            packed_kind_2,
            holey_kind_2,
            already_holey,
            bailout,
            bailout,
        );
        self.bind(already_holey);
    }

    pub unsafe fn maybe_update_length_and_return(
        &self,
        receiver: TNode<JSObject>,
        index: TNode<IntPtrT>,
        value: TNode<Object>,
        update_length: UpdateLength,
    ) {
        if !matches!(update_length, UpdateLength::DontChangeLength) {
            let new_length = self.smi_tag(
                self.signed_word_t(TNode::from_t_node_int_ptr_t(self.int_ptr_add(index, self.int_ptr_constant(1)))),
            );
            self.store_object_field_no_write_barrier_i32::<Smi, { MachineRepresentationOf::<Smi>::VALUE as u8 }>(
                TNode::from_t_node_js_object(receiver),
                offset_of!(JSArray, length) as i32,
                new_length,
            );
        }
        self.return_(value);
    }

    pub unsafe fn store_element_with_capacity(
        &self,
        receiver: TNode<JSObject>,
        receiver_map: TNode<Map>,
        elements: TNode<FixedArrayBase>,
        elements_kind: TNode<Word32T>,
        index: TNode<IntPtrT>,
        value: TNode<Object>,
        context: TNode<Context>,
        slow: Ptr<CodeAssemblerLabel>,
        update_length: UpdateLength,
    ) {
        if !matches!(update_length, UpdateLength::DontChangeLength) {
            // Check if the length property is writable. The fast check is only
            // supported for fast properties.
            self.goto_if(TNode::from_t_node(self.is_dictionary_map(receiver_map)), slow, GotoHint::None);
            // The length property is non-configurable, so it's guaranteed to always
            // be the first property.
            let descriptors = self.load_map_descriptors(receiver_map);
            let details = self.load_details_by_descriptor_entry_i32(descriptors, 0);
            self.goto_if(
                TNode::from_t_node(self.is_set_word32_with_mask(
                    TNode::from_t_node_uint32_t(details),
                    PropertyDetails::ATTRIBUTES_READ_ONLY_MASK as u32,
                )),
                slow,
                GotoHint::None,
            );
        }
        const {
            assert!(
                offset_of!(FixedArray, flexible_array_member_data) as i32
                    == offset_of!(FixedDoubleArray, flexible_array_member_data) as i32
            )
        };
        let header_size: i32 = 7;
        rt::object!(
            check_double_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            check_cow_elements =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let elements_map = self.load_map(TNode::from_t_node_fixed_array_base(elements));
        self.goto_if(
            TNode::from_t_node(self.is_not_fixed_array_map(
                TNode::from_t_node_map(elements_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1635_VALUE.p() }),
            )),
            check_double_elements,
            GotoHint::None,
        );
        // FixedArray backing store -> Smi or object elements.
        {
            let offset = self.element_offset_from_index::<IntPtrT>(index, ElementsKind::PACKED_ELEMENTS, header_size);
            if !self.is_define_keyed_own_in_literal() {
                // Check if we're about to overwrite the hole. We can safely do that
                // only if there can be no setters on the prototype chain.
                // If we know that we're storing beyond the previous array length, we
                // can skip the hole check (and always assume the hole).
                rt::object!(
                    hole_check_passed = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                if matches!(update_length, UpdateLength::DontChangeLength) {
                    let element = cast!(
                        self,
                        self.load_machine_type_with_offset(
                            MachineType::AnyTagged(),
                            elements.to_node_ptr(),
                            offset.to_node_ptr()
                        ),
                        Object
                    );
                    self.goto_if(
                        TNode::from_t_node(self.is_not_the_hole(
                            element,
                            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1715_VALUE.p() }),
                        )),
                        hole_check_passed,
                        GotoHint::None,
                    );
                }
                self.branch_if_prototypes_may_have_read_only_elements(receiver_map, slow, hole_check_passed);
                self.bind(hole_check_passed);
            }
            // Check if the value we're storing matches the elements_kind. Smis
            // can always be stored.
            {
                rt::object!(
                    non_smi_value = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.goto_if_not(
                    TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_object(value))),
                    non_smi_value,
                    GotoHint::None,
                );
                // If we're about to introduce holes, ensure holey elements.
                if matches!(update_length, UpdateLength::BumpLengthWithGap) {
                    self.try_change_to_holey_map_multi(
                        receiver,
                        receiver_map,
                        elements_kind,
                        context,
                        ElementsKind::PACKED_SMI_ELEMENTS,
                        ElementsKind::PACKED_ELEMENTS,
                        slow,
                    );
                }
                self.store_no_write_barrier_with_value(
                    MachineRepresentation::TaggedSigned,
                    elements.to_node_ptr(),
                    offset.to_node_ptr(),
                    value.to_node_ptr(),
                );
                self.maybe_update_length_and_return(receiver, index, value, update_length);
                self.bind(non_smi_value);
            }
            // Check if we already have object elements; just do the store if so.
            {
                rt::object!(
                    must_transition = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                const { assert!(ElementsKind::PACKED_SMI_ELEMENTS as i32 == 0) };
                const { assert!(ElementsKind::HOLEY_SMI_ELEMENTS as i32 == 1) };
                self.goto_if(
                    TNode::from_t_node(self.int32_less_than_or_equal(
                        elements_kind,
                        TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::HOLEY_SMI_ELEMENTS as i32)),
                    )),
                    must_transition,
                    GotoHint::None,
                );
                if matches!(update_length, UpdateLength::BumpLengthWithGap) {
                    self.try_change_to_holey_map(
                        receiver,
                        receiver_map,
                        elements_kind,
                        context,
                        ElementsKind::PACKED_ELEMENTS,
                        slow,
                    );
                }
                self.store_with_value(elements.to_node_ptr(), offset.to_node_ptr(), value.to_node_ptr());
                self.maybe_update_length_and_return(receiver, index, value, update_length);
                self.bind(must_transition);
            }
            // Transition to the required ElementsKind.
            rt::object!(
                transition_to_double =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                transition_to_object =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let native_context = self.load_native_context(context);
            self.goto_if(
                TNode::from_t_node(
                    self.base_torque_generated_exported_macros_assembler
                        .IsHeapNumber(cast!(self, value, Object, HeapObject)),
                ),
                transition_to_double,
                GotoHint::None,
            );
            self.goto_if_not(
                TNode::from_t_node(self.is_undefined(
                    value,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_366_VALUE.p() }),
                )),
                transition_to_object,
                GotoHint::None,
            );
            self.try_rewrite_elements(
                receiver,
                receiver_map,
                elements,
                native_context,
                ElementsKind::PACKED_SMI_ELEMENTS,
                ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                slow,
            );
            // Reload migrated elements.
            let double_elements = self.load_elements(receiver);
            let double_offset =
                self.element_offset_from_index::<IntPtrT>(index, ElementsKind::PACKED_DOUBLE_ELEMENTS, header_size);
            // Make sure we do not store signalling NaNs into double arrays.
            if self.is64() {
                self.store_no_write_barrier_with_value(
                    MachineRepresentation::Word64,
                    double_elements.to_node_ptr(),
                    double_offset.to_node_ptr(),
                    self.uint64_constant(UNDEFINED_NAN_INT64).to_node_ptr(),
                );
            } else {
                const { assert!(UNDEFINED_NAN_LOWER32 == UNDEFINED_NAN_UPPER32) };
                self.store_no_write_barrier_with_value(
                    MachineRepresentation::Word32,
                    double_elements.to_node_ptr(),
                    double_offset.to_node_ptr(),
                    self.uint32_constant(UNDEFINED_NAN_LOWER32).to_node_ptr(),
                );
                self.store_no_write_barrier_with_value(
                    MachineRepresentation::Word32,
                    double_elements.to_node_ptr(),
                    self.int_ptr_add(double_offset, self.int_ptr_constant(INT32_SIZE as isize)).to_node_ptr(),
                    self.uint32_constant(UNDEFINED_NAN_LOWER32).to_node_ptr(),
                );
            }
            self.maybe_update_length_and_return(receiver, index, value, update_length);
            self.bind(transition_to_double);
            // If we're adding holes at the end, always transition to a holey
            // elements kind, otherwise try to remain packed.
            let target_kind: ElementsKind = if matches!(update_length, UpdateLength::BumpLengthWithGap) {
                ElementsKind::HOLEY_DOUBLE_ELEMENTS
            } else {
                ElementsKind::PACKED_DOUBLE_ELEMENTS
            };
            self.try_rewrite_elements(
                receiver,
                receiver_map,
                elements,
                native_context,
                ElementsKind::PACKED_SMI_ELEMENTS,
                target_kind,
                slow,
            );
            // Reload migrated elements.
            let double_elements = self.load_elements(receiver);
            let double_offset =
                self.element_offset_from_index::<IntPtrT>(index, ElementsKind::PACKED_DOUBLE_ELEMENTS, header_size);
            // Make sure we do not store signalling NaNs into double arrays.
            let mut double_value =
                self.float64_silence_nan(self.load_heap_number_value(cast!(self, value, Object, HeapObject)));
            self.store_no_write_barrier_with_value(
                MachineRepresentation::Float64,
                double_elements.to_node_ptr(),
                double_offset.to_node_ptr(),
                double_value.to_node_ptr(),
            );
            self.maybe_update_length_and_return(receiver, index, value, update_length);
            self.bind(transition_to_object);
            // If we're adding holes at the end, always transition to a holey
            // elements kind, otherwise try to remain packed.
            let target_kind: ElementsKind = if matches!(update_length, UpdateLength::BumpLengthWithGap) {
                ElementsKind::HOLEY_ELEMENTS
            } else {
                ElementsKind::PACKED_ELEMENTS
            };
            self.try_rewrite_elements(
                receiver,
                receiver_map,
                elements,
                native_context,
                ElementsKind::PACKED_SMI_ELEMENTS,
                target_kind,
                slow,
            );
            // The elements backing store didn't change, no reload necessary.
            self.store_with_value(elements.to_node_ptr(), offset.to_node_ptr(), value.to_node_ptr());
            self.maybe_update_length_and_return(receiver, index, value, update_length);
        }
        self.bind(check_double_elements);
        self.goto_if(
            TNode::from_t_node(self.is_not_fixed_double_array_map(
                TNode::from_t_node_map(elements_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1398_VALUE.p() }),
            )),
            check_cow_elements,
            GotoHint::None,
        );
        // FixedDoubleArray backing store -> double elements.
        let offset =
            self.element_offset_from_index::<IntPtrT>(index, ElementsKind::PACKED_DOUBLE_ELEMENTS, header_size);
        if !self.is_define_keyed_own_in_literal() {
            // Check if we're about to overwrite the hole. We can safely do that
            // only if there can be no setters on the prototype chain.
            rt::object!(
                hole_check_passed =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            // If we know that we're storing beyond the previous array length, we
            // can skip the hole check (and always assume the hole).
            if matches!(update_length, UpdateLength::DontChangeLength) {
                rt::object!(
                    found_hole = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                self.load_double_with_undefined_and_hole_check(
                    TNode::from_t_node_fixed_array_base(elements),
                    offset,
                    hole_check_passed,
                    found_hole,
                    MachineType::None_(),
                );
                self.goto(hole_check_passed);
                self.bind(found_hole);
            }
            self.branch_if_prototypes_may_have_read_only_elements(receiver_map, slow, hole_check_passed);
            self.bind(hole_check_passed);
        }
        // Try to store the value as a double.
        {
            rt::object!(
                non_number_value =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                undefined_value =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            // V8_ENABLE_UNDEFINED_DOUBLE
            let mut double_value = self.try_tagged_to_float64(value, undefined_value, non_number_value);
            // Make sure we do not store signalling NaNs into double arrays.
            double_value = self.float64_silence_nan(double_value);
            // If we're about to introduce holes, ensure holey elements.
            if matches!(update_length, UpdateLength::BumpLengthWithGap) {
                self.try_change_to_holey_map(
                    receiver,
                    receiver_map,
                    elements_kind,
                    context,
                    ElementsKind::PACKED_DOUBLE_ELEMENTS,
                    slow,
                );
            }
            self.store_no_write_barrier_with_value(
                MachineRepresentation::Float64,
                elements.to_node_ptr(),
                offset.to_node_ptr(),
                double_value.to_node_ptr(),
            );
            self.maybe_update_length_and_return(receiver, index, value, update_length);
            // Convert undefined to double value.

            self.bind(undefined_value);
            // If we're about to introduce undefined, ensure holey elements.
            self.try_change_to_holey_map(
                receiver,
                receiver_map,
                elements_kind,
                context,
                ElementsKind::PACKED_DOUBLE_ELEMENTS,
                slow,
            );
            if self.is64() {
                self.store_no_write_barrier_with_value(
                    MachineRepresentation::Word64,
                    elements.to_node_ptr(),
                    offset.to_node_ptr(),
                    self.uint64_constant(UNDEFINED_NAN_INT64).to_node_ptr(),
                );
            } else {
                const { assert!(UNDEFINED_NAN_LOWER32 == UNDEFINED_NAN_UPPER32) };
                self.store_no_write_barrier_with_value(
                    MachineRepresentation::Word32,
                    elements.to_node_ptr(),
                    offset.to_node_ptr(),
                    self.uint32_constant(UNDEFINED_NAN_LOWER32).to_node_ptr(),
                );
                self.store_no_write_barrier_with_value(
                    MachineRepresentation::Word32,
                    elements.to_node_ptr(),
                    self.int_ptr_add(offset, self.int_ptr_constant(INT32_SIZE as isize)).to_node_ptr(),
                    self.uint32_constant(UNDEFINED_NAN_LOWER32).to_node_ptr(),
                );
            }
            self.maybe_update_length_and_return(receiver, index, value, update_length);
            self.bind(non_number_value);
        }
        // Transition to object elements.
        let native_context = self.load_native_context(context);
        let target_kind: ElementsKind = if matches!(update_length, UpdateLength::BumpLengthWithGap) {
            ElementsKind::HOLEY_ELEMENTS
        } else {
            ElementsKind::PACKED_ELEMENTS
        };
        self.try_rewrite_elements(
            receiver,
            receiver_map,
            elements,
            native_context,
            ElementsKind::PACKED_DOUBLE_ELEMENTS,
            target_kind,
            slow,
        );
        // Reload migrated elements.
        let fast_elements = self.load_elements(receiver);
        let fast_offset = self.element_offset_from_index::<IntPtrT>(index, ElementsKind::PACKED_ELEMENTS, header_size);
        self.store_with_value(fast_elements.to_node_ptr(), fast_offset.to_node_ptr(), value.to_node_ptr());
        self.maybe_update_length_and_return(receiver, index, value, update_length);
        self.bind(check_cow_elements);
        // TODO(jkummerow): Use grow_elements_capacity instead of bailing out.
        self.goto(slow);
    }

    pub unsafe fn emit_generic_element_store(
        &self,
        receiver: TNode<JSObject>,
        receiver_map: TNode<Map>,
        instance_type: TNode<Uint16T>,
        index: TNode<IntPtrT>,
        value: TNode<Object>,
        context: TNode<Context>,
        slow: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            if_fast = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_in_bounds =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_increment_length_by_one =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_bump_length_with_gap =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_grow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_nonfast =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_typed_array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            if_dictionary =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let elements = self.load_elements(receiver);
        let elements_kind = self.load_map_elements_kind(receiver_map);
        self.branch_integral_t(
            TNode::from_t_node(self.is_fast_elements_kind_int32_t(elements_kind)),
            if_fast,
            if_nonfast,
            BranchHint::None,
        );
        self.bind(if_fast);
        rt::object!(
            if_array = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.is_js_array_instance_type(TNode::from_t_node_uint16_t(instance_type))),
            if_array,
            GotoHint::None,
        );
        let capacity = self.load_fixed_array_base_length(elements);
        self.branch_integral_t(
            TNode::from_t_node(
                self.uint_ptr_less_than(TNode::from_t_node_int_ptr_t(index), TNode::from_t_node_int_ptr_t(capacity)),
            ),
            if_in_bounds,
            if_grow,
            BranchHint::None,
        );
        self.bind(if_array);
        let length = self.positive_smi_untag(self.load_fast_js_array_length(cast!(self, receiver, JSObject, JSArray)));
        self.goto_if(
            TNode::from_t_node(
                self.uint_ptr_less_than(TNode::from_t_node_int_ptr_t(index), TNode::from_t_node_int_ptr_t(length)),
            ),
            if_in_bounds,
            GotoHint::None,
        );
        let capacity = self.load_fixed_array_base_length(elements);
        self.goto_if(
            TNode::from_t_node(self.uint_ptr_greater_than_or_equal(
                TNode::from_t_node_int_ptr_t(index),
                TNode::from_t_node_int_ptr_t(capacity),
            )),
            if_grow,
            GotoHint::None,
        );
        self.branch_integral_t(
            TNode::from_t_node(
                self.word_equal(TNode::from_t_node_int_ptr_t(index), TNode::from_t_node_int_ptr_t(length)),
            ),
            if_increment_length_by_one,
            if_bump_length_with_gap,
            BranchHint::None,
        );
        self.bind(if_in_bounds);
        self.store_element_with_capacity(
            receiver,
            receiver_map,
            elements,
            TNode::from_t_node_int32_t(elements_kind),
            index,
            value,
            context,
            slow,
            UpdateLength::DontChangeLength,
        );
        self.bind(if_increment_length_by_one);
        self.store_element_with_capacity(
            receiver,
            receiver_map,
            elements,
            TNode::from_t_node_int32_t(elements_kind),
            index,
            value,
            context,
            slow,
            UpdateLength::IncrementLengthByOne,
        );
        self.bind(if_bump_length_with_gap);
        self.store_element_with_capacity(
            receiver,
            receiver_map,
            elements,
            TNode::from_t_node_int32_t(elements_kind),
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
        self.bind(if_grow);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"Grow backing store".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1784_VALUE.p() }),
        ));
        // TODO(jkummerow): Support inline backing store growth.
        self.goto(slow);
        // Any ElementsKind > LAST_FAST_ELEMENTS_KIND jumps here for further
        // dispatch.
        self.bind(if_nonfast);
        const {
            assert!(
                ElementsKind::LAST_ELEMENTS_KIND as i32
                    == ElementsKind::LAST_RAB_GSAB_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32
            )
        };
        self.goto_if(
            TNode::from_t_node(self.int32_greater_than_or_equal(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(
                    self.int32_constant(ElementsKind::FIRST_FIXED_TYPED_ARRAY_ELEMENTS_KIND as i32),
                ),
            )),
            if_typed_array,
            GotoHint::None,
        );
        self.goto_if(
            TNode::from_t_node(self.word32_equal_word32_t(
                TNode::from_t_node_int32_t(elements_kind),
                TNode::from_t_node_int32_t(self.int32_constant(ElementsKind::DICTIONARY_ELEMENTS as i32)),
            )),
            if_dictionary,
            GotoHint::None,
        );
        self.goto(slow);
        self.bind(if_dictionary);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"Dictionary".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1358_VALUE.p() }),
        ));
        // TODO(jkummerow): Support storing to dictionary elements.
        self.goto(slow);
        self.bind(if_typed_array);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"Typed array".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_611_VALUE.p() }),
        ));
        // TODO(jkummerow): Support typed arrays. Note: RAB / GSAB backed typed
        // arrays end up here too.
        self.goto(slow);
    }

    pub unsafe fn lookup_property_on_prototype_chain(
        &self,
        receiver_map: TNode<Map>,
        name: TNode<Name>,
        accessor: Ptr<CodeAssemblerLabel>,
        var_accessor_pair: Ptr<TypedCodeAssemblerVariable<Object>>,
        var_accessor_holder: Ptr<TypedCodeAssemblerVariable<HeapObject>>,
        readonly: Ptr<CodeAssemblerLabel>,
        bailout: Ptr<CodeAssemblerLabel>,
    ) {
        rt::object!(
            ok_to_write =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            var_holder = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            var_holder_map = TypedCodeAssemblerVariable::<Map>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_MAP as u8 }>(
                self.base_code_assembler.p()
            )
        );
        var_holder.assign(TNode::<HeapObject>::from_t_node_js_prototype(self.load_map_prototype(receiver_map)));
        var_holder_map.assign(self.load_map(var_holder.value()));
        rt::object!(
            loop_ = CodeAssemblerLabel::construct_with_vars(
                self.base_code_assembler.p(),
                initializer_list::of(&[var_holder.cast(), var_holder_map.cast()]),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        self.goto(loop_);
        self.bind(loop_);
        {
            let holder = var_holder.value();
            self.goto_if(
                TNode::from_t_node(self.is_null(
                    TNode::from_t_node_heap_object(holder),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1265_VALUE.p() }),
                )),
                ok_to_write,
                GotoHint::None,
            );
            let holder_map = var_holder_map.value();
            let instance_type = self.load_map_instance_type(holder_map);
            rt::object!(
                next_proto =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            {
                rt::object!(
                    found = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    found_fast = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    found_dict = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    found_global = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    TypedCodeAssemblerVariable<HeapObject>,
                    var_meta_storage = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
                    >(self.base_code_assembler.p())
                );
                rt::object!(
                    TypedCodeAssemblerVariable<IntPtrT>,
                    var_entry = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                        { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                    >(self.base_code_assembler.p())
                );
                self.try_lookup_property(
                    holder,
                    holder_map,
                    TNode::from_t_node_uint16_t(instance_type),
                    name,
                    found_fast,
                    found_dict,
                    found_global,
                    var_meta_storage,
                    var_entry,
                    next_proto,
                    bailout,
                );
                self.bind(found_fast);
                let descriptors = cast!(self, var_meta_storage.value(), HeapObject, DescriptorArray);
                let name_index = var_entry.value();
                let details = self.load_details_by_key_index(descriptors, name_index);
                self.jump_if_data_property(details, ok_to_write, readonly);
                // Accessor case.
                // TODO(jkummerow): Implement a trimmed-down
                // LoadAccessorFromFastObject.
                self.load_property_from_fast_object_t_node(
                    holder,
                    holder_map,
                    descriptors,
                    name_index,
                    details,
                    var_accessor_pair,
                );
                var_accessor_holder.assign(holder);
                self.goto(accessor);
                self.bind(found_dict);
                let dictionary = cast!(self, var_meta_storage.value(), HeapObject, NameDictionary);
                let entry = var_entry.value();
                let details = self
                    .load_details_by_key_index_container::<NameDictionary, { NameDictionary::ENTRY_DETAILS_INDEX }>(
                        dictionary, entry,
                    );
                self.jump_if_data_property(details, ok_to_write, readonly);
                if !accessor.is_null() {
                    // Accessor case.
                    var_accessor_pair.assign(self.load_value_by_key_index_container::<NameDictionary, { NameDictionary::ENTRY_VALUE_INDEX }>(dictionary, entry));
                    var_accessor_holder.assign(holder);
                    self.goto(accessor);
                } else {
                    self.goto(ok_to_write);
                }
                self.bind(found_global);
                let dictionary = cast!(self, var_meta_storage.value(), HeapObject, GlobalDictionary);
                let entry = var_entry.value();
                let property_cell = cast!(self, self.load_value_by_key_index_container::<GlobalDictionary, { BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_VALUE_INDEX }>(dictionary, entry), Object, PropertyCell);
                let value = self.load_object_field(
                    TNode::from_t_node_property_cell(property_cell),
                    offset_of!(PropertyCell, value) as i32,
                );
                self.goto_if(
                    TNode::from_t_node(self.tagged_equal(
                        TNode::from_t_node_object(value),
                        TNode::from_t_node_the_hole_read_only(self.the_hole_constant()),
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1264_VALUE.p() }),
                    )),
                    next_proto,
                    GotoHint::None,
                );
                let details = self.unsigned(TNode::from_t_node_int32_t(self.load_and_untag_to_word32_object_field(
                    TNode::from_t_node_property_cell(property_cell),
                    offset_of!(PropertyCell, property_details_raw) as i32,
                )));
                self.jump_if_data_property(details, ok_to_write, readonly);
                if !accessor.is_null() {
                    // Accessor case.
                    var_accessor_pair.assign(value);
                    var_accessor_holder.assign(holder);
                    self.goto(accessor);
                } else {
                    self.goto(ok_to_write);
                }
            }
            self.bind(next_proto);
            // Bailout if it can be an integer indexed exotic case.
            self.goto_if(
                TNode::from_t_node(self.is_js_typed_array_instance_type(TNode::from_t_node_uint16_t(instance_type))),
                bailout,
                GotoHint::None,
            );
            let proto = TNode::<HeapObject>::from_t_node_js_prototype(self.load_map_prototype(holder_map));
            self.goto_if(
                TNode::from_t_node(self.is_null(
                    TNode::from_t_node_heap_object(proto),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_74_VALUE.p() }),
                )),
                ok_to_write,
                GotoHint::None,
            );
            var_holder.assign(proto);
            var_holder_map.assign(self.load_map(proto));
            self.goto(loop_);
        }
        self.bind(ok_to_write);
    }

    pub unsafe fn find_candidate_store_ic_transition_map_handler(
        &self,
        map: TNode<Map>,
        name: TNode<Name>,
        slow: Ptr<CodeAssemblerLabel>,
    ) -> TNode<Map> {
        rt::object!(
            TypedCodeAssemblerVariable<Map>,
            var_transition_map = TypedCodeAssemblerVariable::<Map>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_MAP as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            simple_transition =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            transition_array =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            found_handler_candidate =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let maybe_handler = self.load_maybe_weak_object_field(
            TNode::from_t_node_map(map),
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
            >(self.base_code_assembler.p())
        );
        self.dispatch_maybe_object(
            maybe_handler,
            slow,
            slow,
            simple_transition,
            transition_array,
            var_transition_map_or_array,
        );
        self.bind(simple_transition);
        var_transition_map.assign(cast!(self, var_transition_map_or_array.value(), Object, Map));
        self.goto(found_handler_candidate);
        self.bind(transition_array);
        {
            let maybe_handler_map = self.load_map(cast!(self, var_transition_map_or_array.value(), Object, HeapObject));
            self.goto_if_not(
                TNode::from_t_node(self.is_transition_array_map(
                    TNode::from_t_node_map(maybe_handler_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_793_VALUE.p() }),
                )),
                slow,
                GotoHint::None,
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                if_found_candidate =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let transitions = cast!(self, var_transition_map_or_array.value(), Object, TransitionArray);
            self.transition_lookup(name, transitions, if_found_candidate, var_name_index, slow);
            self.bind(if_found_candidate);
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
            var_transition_map.assign(cast!(self, self.get_heap_object_assume_weak(self.load_array_element_i32::<TransitionArray, IntPtrT, MaybeObject, MachineTypeOfUnion<MaybeObject>>(transitions, WeakFixedArray::offset_of_data_start_weak_fixed_array(), var_name_index.value(), key_to_target_offset)), HeapObject, Map));
            self.goto(found_handler_candidate);
        }
        self.bind(found_handler_candidate);
        var_transition_map.value()
    }

    /// If language mode is not provided it is deduced from the feedback slot's
    /// kind.
    pub unsafe fn emit_generic_property_store_exit_point(
        &self,
        receiver: TNode<JSReceiver>,
        receiver_map: TNode<Map>,
        instance_type: TNode<Uint16T>,
        p: Ptr<StoreICParameters>,
        exit_point: Ptr<ExitPoint>,
        slow: Ptr<CodeAssemblerLabel>,
        maybe_language_mode: Maybe<LanguageMode>,
        use_stub_cache: KeyedStoreGenericAssemblerUseStubCache,
    ) {
        // TODO(rmcilroy) Type as Struct once we use a trimmed down
        // LoadAccessorFromFastObject instead of load_property_from_fast_object.
        rt::object!(
            TypedCodeAssemblerVariable<Object>,
            var_accessor_pair = TypedCodeAssemblerVariable::<Object>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<HeapObject>,
            var_accessor_holder = TypedCodeAssemblerVariable::<HeapObject>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_HEAP_OBJECT as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            fast_properties =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            dictionary_properties =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            accessor = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            readonly = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            try_stub_cache =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        let bitfield3 = self.load_map_bit_field3(receiver_map);
        let name = cast!(self, p.name(), Object, Name);
        self.branch_integral_t(
            TNode::from_t_node(
                self.is_set_word32::<{ <BitField<bool, 21, 1>>::MASK_BOOL }>(TNode::from_t_node_uint32_t(bitfield3)),
            ),
            dictionary_properties,
            fast_properties,
            BranchHint::None,
        );
        self.bind(fast_properties);
        {
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"fast property store".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_982_VALUE.p() }),
            ));
            let descriptors = self.load_map_descriptors(receiver_map);
            rt::object!(
                descriptor_found =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                lookup_transition =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            self.cached_descriptor_lookup(
                name,
                receiver_map,
                descriptors,
                bitfield3,
                if self.is_define_keyed_own() { slow } else { descriptor_found },
                var_name_index,
                lookup_transition,
                Ptr::null(),
            );
            // When dealing with class fields defined with define_keyed_own_ic, use the
            // slow path to check the existing property.
            if !self.is_define_keyed_own() {
                self.bind(descriptor_found);
                let name_index = var_name_index.value();
                let details = self.load_details_by_key_index(descriptors, name_index);
                rt::object!(
                    data_property = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                if self.is_define_named_own() {
                    self.jump_if_plain_data_property(details, data_property);
                } else {
                    self.jump_if_data_property(
                        details,
                        data_property,
                        if self.should_reconfigure_existing() { Ptr::null() } else { readonly },
                    );
                }
                if self.should_call_setter() {
                    // Accessor case.
                    // TODO(jkummerow): Implement a trimmed-down
                    // LoadAccessorFromFastObject.
                    self.load_property_from_fast_object_t_node(
                        TNode::from_t_node_js_receiver(receiver),
                        receiver_map,
                        descriptors,
                        name_index,
                        details,
                        var_accessor_pair,
                    );
                    var_accessor_holder.assign(TNode::<HeapObject>::from_t_node_js_receiver(receiver));
                    self.goto(accessor);
                } else {
                    // Handle accessor to data property reconfiguration in runtime.
                    self.goto(slow);
                }
                self.bind(data_property);
                self.check_for_associated_protector(name, slow);
                self.overwrite_existing_fast_data_property(
                    TNode::from_t_node_js_receiver(receiver),
                    receiver_map,
                    descriptors,
                    name_index,
                    details,
                    p.value(),
                    slow,
                    false,
                );
                exit_point.return_(p.value());
            }
            self.bind(lookup_transition);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"lookup transition".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1197_VALUE.p() }),
            ));
            self.check_for_associated_protector(name, slow);
            rt::dcheck!(
                !matches!(use_stub_cache, KeyedStoreGenericAssemblerUseStubCache::UseStubCache) || self.is_set()
            );
            let if_not_found: Ptr<CodeAssemblerLabel> =
                if matches!(use_stub_cache, KeyedStoreGenericAssemblerUseStubCache::UseStubCache) {
                    try_stub_cache
                } else {
                    slow
                };
            let transition_map = self.find_candidate_store_ic_transition_map_handler(receiver_map, name, if_not_found);
            // Validate the transition handler candidate and apply the transition.
            let mut flags = StoreTransitionMapFlags::ValidateTransitionHandler;
            if self.should_check_prototype_validity() {
                flags = StoreTransitionMapFlags::from_raw(
                    (flags as i32 | StoreTransitionMapFlags::CheckPrototypeValidity as i32) as u32,
                );
            }
            self.handle_store_ic_transition_map_handler_case(p, transition_map, slow, flags);
            exit_point.return_(p.value());
        }
        self.bind(dictionary_properties);
        {
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"dictionary property store".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_470_VALUE.p() }),
            ));
            // We checked for LAST_CUSTOM_ELEMENTS_RECEIVER before, which rules out
            // seeing global objects here (which would need special handling).

            rt::object!(
                TypedCodeAssemblerVariable<IntPtrT>,
                var_name_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                dictionary_found = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_name_index.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                not_found = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_name_index.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            let properties = cast!(self, self.load_slow_properties(receiver), HeapObject, NameDictionary);
            // When dealing with class fields defined with define_keyed_own_ic, use the
            // slow path to check the existing property.
            self.name_dictionary_lookup::<NameDictionary, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }>(properties, name, if self.is_define_keyed_own() { slow } else { dictionary_found }, var_name_index, not_found, LookupMode::FindExistingOrInsertionIndex);
            if !self.is_define_keyed_own() {
                self.bind(dictionary_found);
                rt::object!(
                    check_const = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    overwrite = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                rt::object!(
                    done = CodeAssemblerLabel::construct(
                        self.base_code_assembler.p(),
                        CodeAssemblerLabelType::NonDeferred
                    )
                );
                let details = self
                    .load_details_by_key_index_container::<NameDictionary, { NameDictionary::ENTRY_DETAILS_INDEX }>(
                        properties,
                        var_name_index.value(),
                    );
                if self.is_define_named_own() {
                    self.jump_if_plain_data_property(details, check_const);
                } else {
                    self.jump_if_data_property(
                        details,
                        check_const,
                        if self.should_reconfigure_existing() { Ptr::null() } else { readonly },
                    );
                }
                if self.should_call_setter() {
                    // Accessor case.
                    var_accessor_pair.assign(self.load_value_by_key_index_container::<NameDictionary, { NameDictionary::ENTRY_VALUE_INDEX }>(properties, var_name_index.value()));
                    var_accessor_holder.assign(TNode::<HeapObject>::from_t_node_js_receiver(receiver));
                    self.goto(accessor);
                } else {
                    // We must reconfigure an accessor property to a data property
                    // here, let the runtime take care of that.
                    self.goto(slow);
                }
                self.bind(check_const);
                self.goto(overwrite);
                self.bind(overwrite);
                self.check_for_associated_protector(name, slow);
                self.store_value_by_key_index(
                    properties,
                    var_name_index.value(),
                    p.value(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                self.goto(done);
                self.bind(done);
                exit_point.return_(p.value());
            }
            self.bind(not_found);
            // TODO(jkummerow): Also add support to correctly handle integer exotic
            // cases for typed arrays and remove this check here.
            self.goto_if(TNode::from_t_node(self.is_js_typed_array_map(receiver_map)), slow, GotoHint::None);
            self.check_for_associated_protector(name, slow);
            rt::object!(
                extensible =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            rt::object!(
                is_private_symbol =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.goto_if(
                TNode::from_t_node(
                    self.base_torque_generated_exported_macros_assembler.IsPrivateSymbol(TNode::from_t_node_name(name)),
                ),
                is_private_symbol,
                GotoHint::None,
            );
            self.branch_integral_t(
                TNode::from_t_node(
                    self.is_set_word32::<{ <BitField<bool, 27, 1>>::MASK_BOOL }>(TNode::from_t_node_uint32_t(
                        bitfield3,
                    )),
                ),
                extensible,
                slow,
                BranchHint::None,
            );
            self.bind(is_private_symbol);
            // For private names, we miss to the runtime which will throw.
            // For private symbols, we extend and store an own property.
            self.branch_integral_t(
                TNode::from_t_node(self.is_any_private_name(cast!(self, name, Name, Symbol))),
                slow,
                extensible,
                BranchHint::None,
            );
            self.bind(extensible);
            if self.should_check_prototype() {
                rt::dcheck!(self.should_call_setter());
                self.lookup_property_on_prototype_chain(
                    receiver_map,
                    name,
                    accessor,
                    var_accessor_pair,
                    var_accessor_holder,
                    if self.should_reconfigure_existing() { Ptr::null() } else { readonly },
                    slow,
                );
            }
            rt::object!(
                add_dictionary_property_slow =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.invalidate_validity_cell_if_prototype(receiver_map, optional_3::from_value_2(bitfield3));
            self.add_to_dictionary(
                properties,
                name,
                p.value(),
                add_dictionary_property_slow,
                optional_3::from_value(var_name_index.value()),
            );
            exit_point.return_(p.value());
            self.bind(add_dictionary_property_slow);
            exit_point.return_call_runtime_t_node(
                FunctionId::AddDictionaryProperty,
                p.context(),
                p.receiver(),
                name,
                p.value(),
            );
        }
        if self.should_call_setter() {
            self.bind(accessor);
            rt::object!(
                not_callable =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            let accessor_pair = cast!(self, var_accessor_pair.value(), Object, HeapObject);
            self.goto_if(
                TNode::from_t_node(self.base_torque_generated_exported_macros_assembler.IsAccessorInfo(accessor_pair)),
                slow,
                GotoHint::None,
            );
            let setter = cast!(
                self,
                self.load_accessor_pair_setter(cast!(self, accessor_pair, HeapObject, AccessorPair)),
                Object,
                HeapObject
            );
            let setter_map = self.load_map(setter);
            // FunctionTemplateInfo setters are not supported yet.
            self.goto_if(
                TNode::from_t_node(self.is_function_template_info_map(
                    TNode::from_t_node_map(setter_map),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1525_VALUE.p() }),
                )),
                slow,
                GotoHint::None,
            );
            self.goto_if_not(TNode::from_t_node(self.is_callable_map(setter_map)), not_callable, GotoHint::None);
            self.call::<HeapObject>(p.context(), setter, receiver, p.value());
            exit_point.return_(p.value());
            self.bind(not_callable);
            let mut language_mode = LanguageMode::Sloppy;
            if maybe_language_mode.to(language_mode.p()) {
                if matches!(language_mode, LanguageMode::Strict) {
                    exit_point.return_call_runtime_t_node(
                        FunctionId::ThrowTypeError,
                        p.context(),
                        self.smi_constant_message_template(MessageTemplate::NoSetterInCallback),
                        name,
                        var_accessor_holder.value(),
                    );
                } else {
                    exit_point.return_(p.value());
                }
            } else {
                self.call_runtime_with_3_args_2::<Smi, Name, HeapObject>(
                    FunctionId::ThrowTypeErrorIfStrict,
                    TNode::from_t_node_context(p.context()),
                    self.smi_constant_message_template(MessageTemplate::NoSetterInCallback),
                    name,
                    var_accessor_holder.value(),
                );
                exit_point.return_(p.value());
            }
        }
        if !self.should_reconfigure_existing() && !self.is_any_define_own() {
            self.bind(readonly);
            let mut language_mode = LanguageMode::Sloppy;
            if maybe_language_mode.to(language_mode.p()) {
                if matches!(language_mode, LanguageMode::Strict) {
                    let type_ =
                        self.typeof_(TNode::from_t_node_js_any(p.receiver()), optional_3::new(), optional_3::new());
                    self.throw_type_error_object(
                        p.context(),
                        MessageTemplate::StrictReadOnlyProperty,
                        optional_3::from_value_3::<_, Name>(name),
                        optional_3::from_value_3::<_, String>(type_),
                        optional_3::from_value_3::<_, JSAny>(p.receiver()),
                    );
                } else {
                    exit_point.return_(p.value());
                }
            } else {
                self.call_runtime_with_4_args_2::<Object, Smi, Name, String, JSAny>(
                    FunctionId::ThrowTypeErrorIfStrict,
                    TNode::from_t_node_context(p.context()),
                    self.smi_constant_message_template(MessageTemplate::StrictReadOnlyProperty),
                    name,
                    self.typeof_(TNode::from_t_node_js_any(p.receiver()), optional_3::new(), optional_3::new()),
                    p.receiver(),
                );
                exit_point.return_(p.value());
            }
        }
        if matches!(use_stub_cache, KeyedStoreGenericAssemblerUseStubCache::UseStubCache) {
            rt::dcheck!(self.is_set());
            self.bind(try_stub_cache);
            // Do megamorphic cache lookup only for Api objects where it definitely
            // pays off.
            self.goto_if_not(
                TNode::from_t_node(self.is_js_api_object_instance_type(TNode::from_t_node_uint16_t(instance_type))),
                slow,
                GotoHint::None,
            );
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"stub cache probe".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_91_VALUE.p() }),
            ));
            rt::object!(
                TypedCodeAssemblerVariable<MaybeObject>,
                var_handler = TypedCodeAssemblerVariable::<MaybeObject>::construct::<
                    { PHI_MACHINE_REPRESENTATION_OF_MAYBE_OBJECT as u8 },
                >(self.base_code_assembler.p())
            );
            rt::object!(
                found_handler = CodeAssemblerLabel::construct_with_merged_variable(
                    self.base_code_assembler.p(),
                    var_handler.cast(),
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                stub_cache_miss =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
            );
            self.try_probe_stub_cache(
                p.stub_cache(self.isolate()),
                TNode::from_t_node_js_receiver(receiver),
                receiver_map,
                name,
                found_handler,
                var_handler,
                stub_cache_miss,
            );
            self.bind(found_handler);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"KeyedStoreGeneric found handler".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1374_VALUE.p() }),
            ));
            self.handle_store_ic_handler_case(
                p,
                var_handler.value(),
                stub_cache_miss,
                ICMode::NonGlobalIC,
                ElementSupport::OnlyProperties,
            );
            self.bind(stub_cache_miss);
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"KeyedStoreGeneric_miss".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_940_VALUE.p() }),
            ));
            self.tail_call_runtime_heap_object_js_any(
                FunctionId::KeyedStoreIC_Miss,
                TNode::from_t_node_context(p.context()),
                p.value(),
                p.slot(),
                p.vector(),
                p.receiver(),
                name,
            );
        }
    }

    /// Helper that is used by the public keyed_store_generic, keyed_store_megamorphic
    /// and store_property.
    /// Helper that is used by the public keyed_store_generic and by store_property.
    pub unsafe fn keyed_store_generic_with_context(
        &self,
        context: TNode<Context>,
        receiver_maybe_smi: TNode<JSAny>,
        key: TNode<Object>,
        value: TNode<Object>,
        language_mode: Maybe<LanguageMode>,
        use_stub_cache: KeyedStoreGenericAssemblerUseStubCache,
        slot: TNode<TaggedIndex>,
        maybe_vector: TNode<HeapObject>,
    ) {
        rt::dcheck!(!matches!(use_stub_cache, KeyedStoreGenericAssemblerUseStubCache::UseStubCache) || self.is_set());
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(self.base_code_assembler.p())
        );
        rt::object!(
            TypedCodeAssemblerVariable<Name>,
            var_unique = TypedCodeAssemblerVariable::<Name>::construct::<{ PHI_MACHINE_REPRESENTATION_OF_NAME as u8 }>(
                self.base_code_assembler.p()
            )
        );
        rt::object!(
            if_index = CodeAssemblerLabel::construct_with_merged_variable(
                self.base_code_assembler.p(),
                var_index.cast(),
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_unique_name =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            not_internalized =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            slow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(receiver_maybe_smi))),
            slow,
            GotoHint::None,
        );
        let receiver = cast!(self, receiver_maybe_smi, JSAny, JSAnyNotSmi);
        let receiver_map = self.load_map(TNode::from_t_node_js_any_not_smi(receiver));
        let instance_type = self.load_map_instance_type(receiver_map);
        // Receivers requiring non-standard element accesses (interceptors, access
        // checks, strings and string wrappers, proxies) are handled in the runtime.
        self.goto_if(
            TNode::from_t_node(
                self.is_custom_elements_receiver_instance_type(TNode::from_t_node_uint16_t(instance_type)),
            ),
            slow,
            GotoHint::None,
        );
        self.try_to_name(key, if_index, var_index, if_unique_name, var_unique, slow, not_internalized);
        self.bind(if_index);
        self.comment_message_with_source_location(MessageWithSourceLocation::new(
            c"integer index".p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1354_VALUE.p() }),
        ));
        self.emit_generic_element_store(
            cast!(self, receiver, JSAnyNotSmi, JSObject),
            receiver_map,
            instance_type,
            var_index.value(),
            value,
            context,
            slow,
        );
        self.bind(if_unique_name);
        {
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"key is unique name".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_564_VALUE.p() }),
            ));
            let mut p = self.make_store_ic_parameters_js_any_not_smi(
                context,
                receiver,
                receiver_map,
                TNode::from_t_node_name(var_unique.value()),
                value,
                optional_3::from_nullopt_t(NULLOPT),
                slot,
                maybe_vector,
                StoreICMode::Default,
            );
            rt::scoped!(ExitPoint, direct_exit = ExitPoint::new(self.base.base.p()));
            self.emit_generic_property_store_exit_point(
                cast!(self, receiver, JSAnyNotSmi, JSReceiver),
                receiver_map,
                instance_type,
                p.p(),
                direct_exit.p(),
                slow,
                language_mode,
                use_stub_cache,
            );
        }
        self.bind(not_internalized);
        if FlagValues::INTERNALIZE_ON_THE_FLY.to_value() {
            rt::object!(
                if_unknown =
                    CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
            );
            self.try_internalize_string(
                cast!(self, key, Object, String),
                if_index,
                var_index,
                if_unique_name,
                var_unique,
                if_unknown,
                slow,
            );
            // The store will put the name into the string table in any case.
            self.bind(if_unknown);
            var_unique.assign(cast!(
                self,
                self.call_runtime_with_arg::<Object>(
                    FunctionId::InternalizeString,
                    TNode::from_t_node_context(context),
                    key
                ),
                Object,
                Name
            ));
            self.goto(if_unique_name);
        } else {
            self.goto(slow);
        }
        self.bind(slow);
        if self.is_set() || self.is_define_named_own() {
            // The define_named_own_ic hacky reuse should never reach here.
            self.comment_message_with_source_location(MessageWithSourceLocation::new(
                c"KeyedStoreGeneric_slow".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_393_VALUE.p() }),
            ));
            self.tail_call_runtime_object_function_id_t_node::<JSAnyNotSmi>(
                FunctionId::SetKeyedProperty,
                TNode::from_t_node_context(context),
                receiver,
                key,
                value,
            );
        } else if self.is_define_keyed_own() {
            self.tail_call_runtime_object_function_id_t_node::<JSAnyNotSmi>(
                FunctionId::DefineObjectOwnProperty,
                TNode::from_t_node_context(context),
                receiver,
                key,
                value,
            );
        } else {
            rt::dcheck!(self.is_define_keyed_own_in_literal());
            let flags = self
                .smi_constant_define_keyed_own_property_in_literal_flag(DefineKeyedOwnPropertyInLiteralFlag::NoFlags);
            let invalid_slot = self.tagged_index_constant(FeedbackSlot::invalid().to_int() as isize);
            self.tail_call_runtime_object_smi(
                FunctionId::DefineKeyedOwnPropertyInLiteral,
                TNode::from_t_node_context(context),
                receiver,
                key,
                value,
                flags,
                self.undefined_constant(),
                invalid_slot,
            );
        }
    }

    pub unsafe fn keyed_store_generic(&self) {
        let receiver = self.parameter::<JSAny>(
            StoreNoFeedbackDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1091_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            StoreNoFeedbackDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1851_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreNoFeedbackDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1136_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreNoFeedbackDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1138_VALUE.p() }),
        );
        self.keyed_store_generic_with_context(
            context,
            receiver,
            name,
            value,
            nothing::<LanguageMode>(),
            KeyedStoreGenericAssemblerUseStubCache::DontUseStubCache,
            TNode::new(),
            TNode::new(),
        );
    }

    pub unsafe fn keyed_store_megamorphic(&self) {
        rt::dcheck!(self.is_set()); // Only [[Set]] handlers are stored in the stub cache.
        let receiver = self.parameter::<JSAny>(
            StoreWithVectorDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1839_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_509_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreWithVectorDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_329_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreWithVectorDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_459_VALUE.p() }),
        );
        let slot = self.parameter::<TaggedIndex>(
            StoreWithVectorDescriptorParameterIndices::Slot as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1304_VALUE.p() }),
        );
        let maybe_vector = self.parameter::<HeapObject>(
            StoreWithVectorDescriptorParameterIndices::Vector as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_451_VALUE.p() }),
        );
        self.keyed_store_generic_with_context(
            context,
            receiver,
            name,
            value,
            nothing::<LanguageMode>(),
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
        &self,
        context: TNode<Context>,
        receiver: TNode<JSAny>,
        key: TNode<Object>,
        value: TNode<Object>,
        language_mode: LanguageMode,
    ) {
        self.keyed_store_generic_with_context(
            context,
            receiver,
            key,
            value,
            just_copy(language_mode),
            KeyedStoreGenericAssemblerUseStubCache::DontUseStubCache,
            TNode::new(),
            TNode::new(),
        );
    }

    pub unsafe fn store_ic_no_feedback(&self) {
        let receiver_maybe_smi = self.parameter::<JSAny>(
            StoreNoFeedbackDescriptorParameterIndices::Receiver as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_653_VALUE.p() }),
        );
        let name = self.parameter::<Object>(
            StoreNoFeedbackDescriptorParameterIndices::Name as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_511_VALUE.p() }),
        );
        let value = self.parameter::<Object>(
            StoreNoFeedbackDescriptorParameterIndices::Value as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2091_VALUE.p() }),
        );
        let context = self.parameter::<Context>(
            StoreNoFeedbackDescriptorParameterIndices::CONTEXT as i32,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_1415_VALUE.p() }),
        );
        rt::object!(
            miss = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::object!(
            store_property =
                CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        self.goto_if(
            TNode::from_t_node(self.tagged_is_smi(TNode::from_t_node_js_any(receiver_maybe_smi))),
            miss,
            GotoHint::None,
        );
        let receiver = cast!(self, receiver_maybe_smi, JSAny, JSAnyNotSmi);
        let receiver_map = self.load_map(TNode::from_t_node_js_any_not_smi(receiver));
        let instance_type = self.load_map_instance_type(receiver_map);
        // Receivers requiring non-standard element accesses (interceptors, access
        // checks, strings and string wrappers, proxies) are handled in the runtime.
        self.goto_if(
            TNode::from_t_node(self.is_special_receiver_instance_type(TNode::from_t_node_uint16_t(instance_type))),
            miss,
            GotoHint::None,
        );
        // Using KeyedStoreGenericAssembler for named stores is a hack (see
        // DefineNamedOwnICNoFeedbackGenerator::Generate). For the "no feedback"
        // case, using DefineNamedOwn is fine below.
        let mut p = self.make_store_ic_parameters_js_any_not_smi(
            context,
            receiver,
            receiver_map,
            name,
            value,
            optional_3::from_nullopt_t(NULLOPT),
            TNode::new(),
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
            if self.is_define_named_own() { StoreICMode::DefineNamedOwn } else { StoreICMode::Default },
        );
        self.emit_generic_property_store(
            cast!(self, receiver, JSAnyNotSmi, JSReceiver),
            receiver_map,
            instance_type,
            p.p(),
            miss,
        );
        self.bind(miss);
        let runtime: FunctionId =
            if self.is_define_named_own() { FunctionId::DefineNamedOwnIC_Miss } else { FunctionId::StoreIC_Miss };
        let slot = self.tagged_index_constant(FeedbackSlot::invalid().to_int() as isize);
        self.tail_call_runtime_undefined(
            runtime,
            TNode::from_t_node_context(context),
            value,
            slot,
            self.undefined_constant(),
            receiver_maybe_smi,
            name,
        );
    }

    /// Generates code for [[Set]] or [[create_data_property]] operation,
    /// the |unique_name| is supposed to be unique otherwise this code will
    /// always go to runtime.
    pub unsafe fn store_property_js_receiver(
        &self,
        context: TNode<Context>,
        receiver: TNode<JSReceiver>,
        is_simple_receiver: TNode<BoolT>,
        unique_name: TNode<Name>,
        value: TNode<Object>,
        language_mode: LanguageMode,
    ) {
        let receiver_map = self.load_map(TNode::from_t_node_js_receiver(receiver));
        let mut p = self.make_store_ic_parameters_js_any_not_smi(
            context,
            TNode::from_t_node_js_receiver(receiver),
            receiver_map,
            TNode::from_t_node_name(unique_name),
            value,
            optional_3::from_nullopt_t(NULLOPT),
            TNode::new(),
            TNode::from_t_node_undefined_read_only(self.undefined_constant()),
            StoreICMode::Default,
        );
        rt::object!(
            done = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::NonDeferred)
        );
        rt::object!(
            slow = CodeAssemblerLabel::construct(self.base_code_assembler.p(), CodeAssemblerLabelType::Deferred)
        );
        rt::scoped!(
            ExitPoint,
            exit_point = ExitPoint::with_indirect_return_handler(
                self.base.base.p(),
                Ptr::to(
                    &mut rt::scoped::<function<*const __policy_storage, *mut TNode<Object>>>(rt::function!(
                        move |result: *mut TNode<Object>| {
                            self.goto(done);
                        }
                    ))
                    .0
                )
            )
        );
        self.goto_if_not(TNode::from_t_node(is_simple_receiver), slow, GotoHint::None);
        let instance_type = self.load_map_instance_type(receiver_map);
        self.emit_generic_property_store_exit_point(
            receiver,
            receiver_map,
            instance_type,
            p.p(),
            exit_point.p(),
            slow,
            just_copy(language_mode),
            KeyedStoreGenericAssemblerUseStubCache::DontUseStubCache,
        );
        self.bind(slow);
        if self.is_define_keyed_own_in_literal() {
            let flags = self
                .smi_constant_define_keyed_own_property_in_literal_flag(DefineKeyedOwnPropertyInLiteralFlag::NoFlags);
            let slot = self.tagged_index_constant(FeedbackSlot::invalid().to_int() as isize);
            self.call_runtime_name(
                FunctionId::DefineKeyedOwnPropertyInLiteral,
                TNode::from_t_node_context(context),
                receiver,
                unique_name,
                value,
                flags,
                p.vector(),
                slot,
            );
        } else {
            self.call_runtime_t_node_function_id::<JSReceiver, Name>(
                FunctionId::SetKeyedProperty,
                TNode::from_t_node_context(context),
                receiver,
                unique_name,
                value,
            );
        }
        self.goto(done);
        self.bind(done);
    }
}
