// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-collections-gen.cc, src/builtins/builtins-collections-gen.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::csa_types::{
    TorqueStructIteratorRecord, TorqueStructKeyIndexPair, TorqueStructKeyValueIndexTuple, TorqueStructKeyValuePair,
    TorqueStructOrderedHashSetIndexPair,
};
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::{
    __Cr_function_02e11, __Cr_function_7c2b3, __Cr_function_fn_38493, __Cr_function_fn_490df, __Cr_function_fn_96454,
    __Cr_function_fn_b90d2, __Cr_function_fn_d212b, __Cr_function_fn_dc6de, __policy_storage,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair_2c20, pair_TNode_Object_const_i8_ptr, pair_a0c8};
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::lib::tuple::{
    tuple_6058, tuple_TNode_JSAny_92e7, tuple_TNode_JSAny_ref_9775, tuple_TNode_Object_ref_472e, tuple_a65e,
};
use crate::src::base::bit_field::BitField_bool_3_1;
use crate::src::base::flags::Flags;
use crate::src::base::hashing::{kRapidhashSecret1, kRapidhashSecret2};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::base_Vector_02473;
use crate::src::builtins::builtins::Generate;
use crate::src::builtins::builtins_constructor_gen::ConstructorBuiltinsAssembler;
use crate::src::builtins::builtins_descriptors::{
    Builtin_MapConstructor_InterfaceDescriptor, Builtin_MapConstructor_InterfaceDescriptor_ParameterIndices,
    Builtin_MapIteratorPrototypeNext_InterfaceDescriptor,
    Builtin_MapIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
    Builtin_MapPrototypeDelete_InterfaceDescriptor, Builtin_MapPrototypeDelete_InterfaceDescriptor_ParameterIndices,
    Builtin_MapPrototypeEntries_InterfaceDescriptor, Builtin_MapPrototypeEntries_InterfaceDescriptor_ParameterIndices,
    Builtin_MapPrototypeForEach_InterfaceDescriptor, Builtin_MapPrototypeForEach_InterfaceDescriptor_ParameterIndices,
    Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor,
    Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices,
    Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor,
    Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices,
    Builtin_MapPrototypeGetSize_InterfaceDescriptor, Builtin_MapPrototypeGetSize_InterfaceDescriptor_ParameterIndices,
    Builtin_MapPrototypeGet_InterfaceDescriptor, Builtin_MapPrototypeGet_InterfaceDescriptor_ParameterIndices,
    Builtin_MapPrototypeHas_InterfaceDescriptor, Builtin_MapPrototypeHas_InterfaceDescriptor_ParameterIndices,
    Builtin_MapPrototypeKeys_InterfaceDescriptor, Builtin_MapPrototypeKeys_InterfaceDescriptor_ParameterIndices,
    Builtin_MapPrototypeSet_InterfaceDescriptor, Builtin_MapPrototypeSet_InterfaceDescriptor_ParameterIndices,
    Builtin_MapPrototypeValues_InterfaceDescriptor, Builtin_MapPrototypeValues_InterfaceDescriptor_ParameterIndices,
    Builtin_SetConstructor_InterfaceDescriptor, Builtin_SetConstructor_InterfaceDescriptor_ParameterIndices,
    Builtin_SetIteratorPrototypeNext_InterfaceDescriptor,
    Builtin_SetIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices, Builtin_SetPrototypeAdd_InterfaceDescriptor,
    Builtin_SetPrototypeAdd_InterfaceDescriptor_ParameterIndices, Builtin_SetPrototypeDelete_InterfaceDescriptor,
    Builtin_SetPrototypeDelete_InterfaceDescriptor_ParameterIndices, Builtin_SetPrototypeEntries_InterfaceDescriptor,
    Builtin_SetPrototypeEntries_InterfaceDescriptor_ParameterIndices, Builtin_SetPrototypeForEach_InterfaceDescriptor,
    Builtin_SetPrototypeForEach_InterfaceDescriptor_ParameterIndices, Builtin_SetPrototypeGetSize_InterfaceDescriptor,
    Builtin_SetPrototypeGetSize_InterfaceDescriptor_ParameterIndices, Builtin_SetPrototypeHas_InterfaceDescriptor,
    Builtin_SetPrototypeHas_InterfaceDescriptor_ParameterIndices, Builtin_SetPrototypeValues_InterfaceDescriptor,
    Builtin_SetPrototypeValues_InterfaceDescriptor_ParameterIndices, Builtin_WeakMapConstructor_InterfaceDescriptor,
    Builtin_WeakMapConstructor_InterfaceDescriptor_ParameterIndices,
    Builtin_WeakMapPrototypeDelete_InterfaceDescriptor,
    Builtin_WeakMapPrototypeDelete_InterfaceDescriptor_ParameterIndices,
    Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor,
    Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices,
    Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor,
    Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices,
    Builtin_WeakMapPrototypeGet_InterfaceDescriptor, Builtin_WeakMapPrototypeGet_InterfaceDescriptor_ParameterIndices,
    Builtin_WeakMapPrototypeHas_InterfaceDescriptor, Builtin_WeakMapPrototypeHas_InterfaceDescriptor_ParameterIndices,
    Builtin_WeakMapPrototypeSet_InterfaceDescriptor, Builtin_WeakMapPrototypeSet_InterfaceDescriptor_ParameterIndices,
    Builtin_WeakSetConstructor_InterfaceDescriptor, Builtin_WeakSetConstructor_InterfaceDescriptor_ParameterIndices,
    Builtin_WeakSetPrototypeAdd_InterfaceDescriptor, Builtin_WeakSetPrototypeAdd_InterfaceDescriptor_ParameterIndices,
    Builtin_WeakSetPrototypeDelete_InterfaceDescriptor,
    Builtin_WeakSetPrototypeDelete_InterfaceDescriptor_ParameterIndices,
    Builtin_WeakSetPrototypeHas_InterfaceDescriptor, Builtin_WeakSetPrototypeHas_InterfaceDescriptor_ParameterIndices,
};
use crate::src::builtins::builtins_iterator_gen::IteratorBuiltinsAssembler;
use crate::src::builtins::copies::lib::source_location::{
    __Cr_source_location___impl_value_00d45, __Cr_source_location___impl_value_032a2,
    __Cr_source_location___impl_value_094b1, __Cr_source_location___impl_value_0d438,
    __Cr_source_location___impl_value_0d524, __Cr_source_location___impl_value_0db83,
    __Cr_source_location___impl_value_10f3a, __Cr_source_location___impl_value_130e4,
    __Cr_source_location___impl_value_1354f, __Cr_source_location___impl_value_174d9,
    __Cr_source_location___impl_value_18286, __Cr_source_location___impl_value_1acea,
    __Cr_source_location___impl_value_1b9e6, __Cr_source_location___impl_value_1c227,
    __Cr_source_location___impl_value_1c9b3, __Cr_source_location___impl_value_1e217,
    __Cr_source_location___impl_value_1eebc, __Cr_source_location___impl_value_1ff37,
    __Cr_source_location___impl_value_20b25, __Cr_source_location___impl_value_2444a,
    __Cr_source_location___impl_value_25bf6, __Cr_source_location___impl_value_265b9,
    __Cr_source_location___impl_value_27031, __Cr_source_location___impl_value_28395,
    __Cr_source_location___impl_value_2afd1, __Cr_source_location___impl_value_2bf42,
    __Cr_source_location___impl_value_2c121, __Cr_source_location___impl_value_2d957,
    __Cr_source_location___impl_value_2e8f2, __Cr_source_location___impl_value_306c8,
    __Cr_source_location___impl_value_3204b, __Cr_source_location___impl_value_3b847,
    __Cr_source_location___impl_value_3cd75, __Cr_source_location___impl_value_3dd46,
    __Cr_source_location___impl_value_3e38e, __Cr_source_location___impl_value_3e488,
    __Cr_source_location___impl_value_41324, __Cr_source_location___impl_value_44983,
    __Cr_source_location___impl_value_44aae, __Cr_source_location___impl_value_49892,
    __Cr_source_location___impl_value_4b23e, __Cr_source_location___impl_value_4f370,
    __Cr_source_location___impl_value_4fb95, __Cr_source_location___impl_value_502d3,
    __Cr_source_location___impl_value_534f8, __Cr_source_location___impl_value_5b33d,
    __Cr_source_location___impl_value_5bdc6, __Cr_source_location___impl_value_5e55a,
    __Cr_source_location___impl_value_5f92b, __Cr_source_location___impl_value_60cb4,
    __Cr_source_location___impl_value_60ebb, __Cr_source_location___impl_value_62b42,
    __Cr_source_location___impl_value_63560, __Cr_source_location___impl_value_64604,
    __Cr_source_location___impl_value_650f8, __Cr_source_location___impl_value_6579c,
    __Cr_source_location___impl_value_65cfc, __Cr_source_location___impl_value_6bdc8,
    __Cr_source_location___impl_value_6c815, __Cr_source_location___impl_value_6e6ad,
    __Cr_source_location___impl_value_6ff45, __Cr_source_location___impl_value_7044a,
    __Cr_source_location___impl_value_71c53, __Cr_source_location___impl_value_720db,
    __Cr_source_location___impl_value_73364, __Cr_source_location___impl_value_78241,
    __Cr_source_location___impl_value_7a9ba, __Cr_source_location___impl_value_7df76,
    __Cr_source_location___impl_value_7f47e, __Cr_source_location___impl_value_8187e,
    __Cr_source_location___impl_value_81e9a, __Cr_source_location___impl_value_8626f,
    __Cr_source_location___impl_value_869c1, __Cr_source_location___impl_value_878ee,
    __Cr_source_location___impl_value_87ceb, __Cr_source_location___impl_value_896bf,
    __Cr_source_location___impl_value_89969, __Cr_source_location___impl_value_8b9b9,
    __Cr_source_location___impl_value_8c4ee, __Cr_source_location___impl_value_8d42d,
    __Cr_source_location___impl_value_8e26e, __Cr_source_location___impl_value_8e5d5,
    __Cr_source_location___impl_value_8e6ce, __Cr_source_location___impl_value_8ee2e,
    __Cr_source_location___impl_value_8f5ab, __Cr_source_location___impl_value_94e64,
    __Cr_source_location___impl_value_980fd, __Cr_source_location___impl_value_9b6a5,
    __Cr_source_location___impl_value_9d553, __Cr_source_location___impl_value_a0636,
    __Cr_source_location___impl_value_a0b4b, __Cr_source_location___impl_value_a383f,
    __Cr_source_location___impl_value_a50c5, __Cr_source_location___impl_value_a5355,
    __Cr_source_location___impl_value_a656d, __Cr_source_location___impl_value_a7396,
    __Cr_source_location___impl_value_a7a93, __Cr_source_location___impl_value_a9572,
    __Cr_source_location___impl_value_aad65, __Cr_source_location___impl_value_aafc5,
    __Cr_source_location___impl_value_ae7cd, __Cr_source_location___impl_value_b3121,
    __Cr_source_location___impl_value_b61b1, __Cr_source_location___impl_value_b691f,
    __Cr_source_location___impl_value_b7895, __Cr_source_location___impl_value_b990a,
    __Cr_source_location___impl_value_bb2d8, __Cr_source_location___impl_value_bbe8f,
    __Cr_source_location___impl_value_be5c5, __Cr_source_location___impl_value_be61f,
    __Cr_source_location___impl_value_c0ed9, __Cr_source_location___impl_value_c21b9,
    __Cr_source_location___impl_value_c2891, __Cr_source_location___impl_value_c66d3,
    __Cr_source_location___impl_value_c6d00, __Cr_source_location___impl_value_c8f8d,
    __Cr_source_location___impl_value_cab8a, __Cr_source_location___impl_value_cde6e,
    __Cr_source_location___impl_value_cf7e2, __Cr_source_location___impl_value_cfc03,
    __Cr_source_location___impl_value_d294f, __Cr_source_location___impl_value_d460f,
    __Cr_source_location___impl_value_d9ff1, __Cr_source_location___impl_value_db4d3,
    __Cr_source_location___impl_value_db506, __Cr_source_location___impl_value_dcafa,
    __Cr_source_location___impl_value_dddf6, __Cr_source_location___impl_value_debd4,
    __Cr_source_location___impl_value_dffd4, __Cr_source_location___impl_value_e1d8b,
    __Cr_source_location___impl_value_e3caa, __Cr_source_location___impl_value_e6a3c,
    __Cr_source_location___impl_value_eca74, __Cr_source_location___impl_value_f0b7d,
    __Cr_source_location___impl_value_f269f, __Cr_source_location___impl_value_f381a,
    __Cr_source_location___impl_value_f5aae, __Cr_source_location___impl_value_f6b58,
    __Cr_source_location___impl_value_f842e, __Cr_source_location___impl_value_f9284,
    __Cr_source_location___impl_value_f9ded, __Cr_source_location___impl_value_fa1f2,
    __Cr_source_location___impl_value_fc774, __Cr_source_location___impl_value_fe814,
    __Cr_source_location___impl_value_fe85f, __Cr_source_location___impl_value_fed44,
};
use crate::src::builtins::copies::lib::tuple::{tie_0742, tie_48a3, tie_TNode_JSAny_45f4, tie_TNode_Object_b16a};
use crate::src::builtins::copies::src::codegen::tnode::{
    PhiMachineRepresentationOf_HeapObject, PhiMachineRepresentationOf_IntPtrT, PhiMachineRepresentationOf_JSObject,
    PhiMachineRepresentationOf_JSReceiver, PhiMachineRepresentationOf_OrderedHashMap,
    PhiMachineRepresentationOf_OrderedHashSet, PhiMachineRepresentationOf_Smi,
};
use crate::src::codegen::code_stub_assembler::{
    CodeStubArguments, CodeStubAssembler, PrototypeCheckAssembler, PrototypeCheckAssembler_DescriptorIndexNameValue,
    code_stub_assembler_allocation_flag, code_stub_assembler_index_advance_mode,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    FindOrderedHashMapEntryDescriptor, FindOrderedHashMapEntryDescriptor_ParameterIndices,
    FindOrderedHashSetEntryDescriptor, FindOrderedHashSetEntryDescriptor_ParameterIndices, MapIteratorToListDescriptor,
    MapIteratorToListDescriptor_ParameterIndices, OrderedHashTableHealIndexDescriptor,
    OrderedHashTableHealIndexDescriptor_ParameterIndices, SetOrSetIteratorToListDescriptor,
    SetOrSetIteratorToListDescriptor_ParameterIndices, WeakCollectionDeleteDescriptor,
    WeakCollectionDeleteDescriptor_ParameterIndices, WeakCollectionSetDescriptor,
    WeakCollectionSetDescriptor_ParameterIndices, WeakMapLookupHashIndexDescriptor,
    WeakMapLookupHashIndexDescriptor_ParameterIndices,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    BoolT, Float64T, Int32T, IntPtrT, IntegralT, PhiMachineRepresentationOf, PhiMachineRepresentationOf_Boolean,
    PhiMachineRepresentationOf_JSAny, PhiMachineRepresentationOf_Object, TNode, TNode_Number,
    TNode_Union_TheHole_JSMessageObject, Uint16T, Uint32T, Uint64T, UintPtrT, Word32T, Word64T, WordT,
    internal_MachineRepresentationOf_01265, internal_value_ba666,
};
use crate::src::common::globals::{branch_hint, goto_hint, iteration_kind, kSmiHashMask, kTaggedSize};
use crate::src::common::message_template::message_template;
use crate::src::compiler::code_assembler::{
    CheckBounds, CodeAssembler, CodeAssemblerLabel, CodeAssemblerState, CodeAssemblerVariable,
    CodeAssembler_CheckedNode, ScopedExceptionHandler, TypedCodeAssemblerVariable, check_bounds,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::protectors::Protectors;
use crate::src::handles::handles::Handle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::elements_kind::{HOLEY_ELEMENTS, PACKED_ELEMENTS};
use crate::src::objects::fixed_array::{ArrayList, FixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{
    EphemeronHashTable, EphemeronHashTableShape, HashTableBase, ObjectHashTableShapeBase, kElementsStartIndex,
    kEntryKeyIndex, kEntrySize,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{HashTableHole, TheHole};
use crate::src::objects::instance_type::kThinStringTagBit;
use crate::src::objects::js_array::{JSArray, JSArrayIterator};
use crate::src::objects::js_collection::{
    JSCollection, JSMap, JSMapIterator, JSSet, JSSetIterator, JSWeakCollection, JSWeakMap, JSWeakSet,
};
use crate::src::objects::js_collection_iterator::JSCollectionIterator;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSMessageObject, JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{
    EphemeronHashTableShape_kHashBits, Object, SKIP_WRITE_BARRIER, UPDATE_EPHEMERON_KEY_WRITE_BARRIER,
    UPDATE_WRITE_BARRIER,
};
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::ordered_hash_table::{
    OrderedHashMap, OrderedHashSet, OrderedHashTable, kClearedTableSentinel, kInitialCapacity, kNotFound,
};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_, ThinString};
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{
    JSAny, JSAnyNotSmi, MaybeObject, Union_JSReceiver_Map_Tuple2_TheHole, Union_Smi_HeapNumber_bc61,
    Union_Smi_Object_aab6, internal_Union_e13b5,
};
use crate::src::roots::roots::{RootIndex, root_index};
use crate::src::runtime::runtime::Runtime;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

impl BaseCollectionsAssembler {
    /// Adds an entry to a collection.  For Maps, properly handles extracting the
    /// key and value from the entry (see LoadKeyValue()).
    pub unsafe fn AddConstructorEntry(
        this: *mut Self,
        variant: BaseCollectionsAssembler_Variant,
        context: TNode<Context>,
        collection: TNode<JSAny>,
        add_function: TNode<Object>,
        key_value: TNode<JSAny>,
        if_may_have_side_effects: *mut CodeAssemblerLabel,
        if_exception: *mut CodeAssemblerLabel,
        var_exception: *mut TypedCodeAssemblerVariable<Object>,
    ) {
        rt::local!(handler, ScopedExceptionHandler);
        ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
            handler,
            &raw mut (*this).base.base_CodeAssembler,
            if_exception,
            var_exception,
        );
        let _handler = rt::guard(handler);
        if variant == Self::kMap || variant == Self::kWeakMap {
            let pair: TorqueStructKeyValuePair = if !if_may_have_side_effects.is_null() {
                TorqueGeneratedExportedMacrosAssembler::LoadKeyValuePairNoSideEffects(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    key_value,
                    if_may_have_side_effects,
                )
            } else {
                TorqueGeneratedExportedMacrosAssembler::LoadKeyValuePair(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    key_value,
                )
            };
            let key_n = TNode::<Object>::new_T::<JSAny>(pair.key);
            let value_n = TNode::<Object>::new_T::<JSAny>(pair.value);
            CodeStubAssembler::Call_TNode_Context_TNode_Object_TNode_JSAny_T_T_51::<Object>(
                &raw mut (*this).base,
                context,
                add_function,
                collection,
                key_n,
                value_n,
            );
        } else {
            CodeStubAssembler::Call_TNode_Context_TNode_Object_TNode_JSAny_T_51::<JSAny>(
                &raw mut (*this).base,
                context,
                add_function,
                collection,
                key_value,
            );
        }
    }

    /// Adds constructor entries to a collection.  Choosing a fast path when
    /// possible.
    pub unsafe fn AddConstructorEntries(
        this: *mut Self,
        variant: BaseCollectionsAssembler_Variant,
        context: TNode<Context>,
        native_context: TNode<NativeContext>,
        collection: TNode<JSAnyNotSmi>,
        initial_entries: TNode<JSAny>,
    ) {
        rt::local!(var_at_least_space_for, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_at_least_space_for,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_at_least_space_for = rt::guard(var_at_least_space_for);
        rt::local!(var_entries_table, TypedCodeAssemblerVariable<HeapObject>);
        TypedCodeAssemblerVariable::<HeapObject>::ctor_T::<{ PhiMachineRepresentationOf_HeapObject }>(
            var_entries_table,
            TNode::<HeapObject>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base,
            )),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_entries_table = rt::guard(var_entries_table);
        rt::local!(var_mode, TypedCodeAssemblerVariable<Int32T>);
        TypedCodeAssemblerVariable::<Int32T>::ctor_T::<{ PhiMachineRepresentationOf }>(
            var_mode,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, kSlow as i32),
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_mode = rt::guard(var_mode);
        rt::local!(if_fast_js_array, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_fast_js_array,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast_js_array = rt::guard(if_fast_js_array);
        rt::local!(allocate_table, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            allocate_table,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _allocate_table = rt::guard(allocate_table);
        // The slow path is taken if the initial add function is modified. This check
        // must precede the kSet fast path below, which has the side effect of
        // exhausting {initial_entries} if it is a JSSetIterator.
        Self::GotoIfInitialAddFunctionModified(
            this,
            variant,
            native_context,
            TNode::<HeapObject>::new_T::<JSAnyNotSmi>(collection),
            allocate_table,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(
                TorqueGeneratedExportedMacrosAssembler::IsFastJSArrayWithNoCustomIteration(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    context,
                    TNode::<Object>::new_T::<JSAny>(initial_entries),
                ),
            ),
            if_fast_js_array,
            goto_hint::kNone,
        );
        if variant == Self::kSet {
            ((**(this as *const *const BaseCollectionsAssembler_vtable)).GetEntriesIfFastCollectionOrIterable)(
                this,
                variant,
                rt::same_bytes(TNode::<Object>::new_T::<JSAny>(initial_entries)),
                rt::same_bytes(context),
                var_entries_table,
                var_at_least_space_for,
                allocate_table,
            );
            TypedCodeAssemblerVariable::<Int32T>::op_assign(
                var_mode,
                CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, kFastCollection as i32),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, allocate_table);
        } else {
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, allocate_table);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base, if_fast_js_array);
        TypedCodeAssemblerVariable::<Int32T>::op_assign(
            var_mode,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, kFastJSArray as i32),
        );
        if variant == Self::kWeakSet || variant == Self::kWeakMap {
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_at_least_space_for,
                CodeStubAssembler::PositiveSmiUntag(
                    &raw mut (*this).base,
                    CodeStubAssembler::LoadFastJSArrayLength(
                        &raw mut (*this).base,
                        <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSArray(
                            &mut CodeAssembler::Cast_T::<JSAny>(
                                &raw mut (*this).base.base_CodeAssembler,
                                initial_entries,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                ),
            );
        } else {
            // TODO(ishell): consider using array length for all collections
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_at_least_space_for,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, kInitialCapacity as isize),
            );
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, allocate_table);
        rt::local!(var_iterator_object, TypedCodeAssemblerVariable<JSReceiver>);
        TypedCodeAssemblerVariable::<JSReceiver>::ctor::<{ PhiMachineRepresentationOf_JSReceiver }>(
            var_iterator_object,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_iterator_object = rt::guard(var_iterator_object);
        rt::local!(var_exception, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            var_exception,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _var_exception = rt::guard(var_exception);
        rt::local!(exit, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(exit, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _exit = rt::guard(exit);
        rt::local!(from_fast_jsarray, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            from_fast_jsarray,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _from_fast_jsarray = rt::guard(from_fast_jsarray);
        rt::local!(from_fast_collection, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            from_fast_collection,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _from_fast_collection = rt::guard(from_fast_collection);
        rt::local!(slow_loop, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(slow_loop, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _slow_loop = rt::guard(slow_loop);
        rt::local!(if_exception, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_exception, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_exception = rt::guard(if_exception);
        CodeStubAssembler::Bind(&raw mut (*this).base, allocate_table);
        let table: TNode<HeapObject> = ((**(this as *const *const BaseCollectionsAssembler_vtable)).AllocateTable)(
            this,
            variant,
            rt::same_bytes(TypedCodeAssemblerVariable::<IntPtrT>::value(var_at_least_space_for)),
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            &raw mut (*this).base,
            TNode::<HeapObject>::new_T::<JSAnyNotSmi>(collection),
            Self::GetTableOffset(this, variant),
            TNode::<Object>::new_T::<HeapObject>(table),
        );
        if variant == Self::kSet {
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                    &raw mut (*this).base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var_mode)),
                    TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                        &raw mut (*this).base.base_CodeAssembler,
                        kFastCollection as i32,
                    )),
                )),
                from_fast_collection,
                goto_hint::kNone,
            );
        }
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var_mode)),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base_CodeAssembler,
                    kFastJSArray as i32,
                )),
            )),
            from_fast_jsarray,
            slow_loop,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base, from_fast_jsarray);
        {
            rt::local!(if_exception_during_fast_iteration, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_exception_during_fast_iteration,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_exception_during_fast_iteration = rt::guard(if_exception_during_fast_iteration);
            rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_index,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                &raw mut (*this).base.base_CodeAssembler,
            );
            let _var_index = rt::guard(var_index);
            let initial_entries_jsarray = CodeAssembler::UncheckedCast::<JSAny, JSArray>(
                &raw mut (*this).base.base_CodeAssembler,
                initial_entries,
            );
            rt::local!(if_may_have_side_effects, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_may_have_side_effects,
                &raw mut (*this).base.base_CodeAssembler,
                CodeAssemblerLabel::kDeferred,
            );
            let _if_may_have_side_effects = rt::guard(if_may_have_side_effects);
            {
                rt::local!(handler, ScopedExceptionHandler);
                ScopedExceptionHandler::ctor_CodeAssemblerLabel_ptr(
                    handler,
                    &raw mut (*this).base.base_CodeAssembler,
                    if_exception_during_fast_iteration,
                    var_exception,
                );
                let _handler = rt::guard(handler);
                Self::AddConstructorEntriesFromFastJSArray(
                    this,
                    variant,
                    context,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    TNode::<JSAny>::new_T::<JSAnyNotSmi>(collection),
                    initial_entries_jsarray,
                    if_may_have_side_effects,
                    var_index,
                );
            }
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, exit);
            if variant == Self::kMap || variant == Self::kWeakMap {
                CodeStubAssembler::Bind(&raw mut (*this).base, if_may_have_side_effects);
                TypedCodeAssemblerVariable::<Int32T>::op_assign(
                    var_mode,
                    CodeAssembler::Int32Constant(&raw mut (*this).base.base_CodeAssembler, kSlow as i32),
                );
                CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, allocate_table);
            }
            CodeStubAssembler::Bind(&raw mut (*this).base, if_exception_during_fast_iteration);
            // In case exception is thrown during collection population, materialize
            // the iteator and execute iterator closing protocol. It might be
            // non-trivial in case "return" callback is added somewhere in the
            // iterator's prototype chain.
            let next_index = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 1),
            );
            TypedCodeAssemblerVariable::<JSReceiver>::op_assign(
                var_iterator_object,
                TNode::<JSReceiver>::new_T::<JSArrayIterator>(
                    TorqueGeneratedExportedMacrosAssembler::CreateArrayIterator_TNode_Number(
                        &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                        CodeStubAssembler::LoadNativeContext(&raw mut (*this).base, context),
                        TNode::<JSReceiver>::new_T::<JSArray>(CodeAssembler::UncheckedCast::<JSAny, JSArray>(
                            &raw mut (*this).base.base_CodeAssembler,
                            initial_entries,
                        )),
                        iteration_kind::kValues,
                        TNode_Number::new_T::<Smi>(CodeStubAssembler::SmiTag(&raw mut (*this).base, next_index)),
                    ),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, if_exception);
        }
        if variant == Self::kSet {
            CodeStubAssembler::Bind(&raw mut (*this).base, from_fast_collection);
            ((**(this as *const *const BaseCollectionsAssembler_vtable)).AddConstructorEntriesFromFastCollection)(
                this,
                variant,
                rt::same_bytes(TNode::<HeapObject>::new_T::<JSAnyNotSmi>(collection)),
                rt::same_bytes(TypedCodeAssemblerVariable::<HeapObject>::value(var_entries_table)),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, exit);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base, slow_loop);
        Self::AddConstructorEntriesFromIterable(
            this,
            variant,
            context,
            TNode::<Context>::new_T::<NativeContext>(native_context),
            TNode::<JSAny>::new_T::<JSAnyNotSmi>(collection),
            initial_entries,
            if_exception,
            var_iterator_object,
            var_exception,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, exit);
        CodeStubAssembler::Bind(&raw mut (*this).base, if_exception);
        let message = TNode::<HeapObject>::new_T::<internal_Union_e13b5<TheHole, JSMessageObject>>(
            CodeStubAssembler::GetPendingMessage(&raw mut (*this).base),
        );
        CodeStubAssembler::SetPendingMessage(
            &raw mut (*this).base,
            TNode_Union_TheHole_JSMessageObject::new_T::<ReadOnly<TheHole>>(CodeStubAssembler::TheHoleConstant(
                &raw mut (*this).base,
            )),
        );
        // iterator.next field is not used by IteratorCloseOnException.
        let iterator = TorqueStructIteratorRecord {
            object: TypedCodeAssemblerVariable::<JSReceiver>::value(var_iterator_object),
            next: TNode::<JSAny>::new(),
        };
        TorqueGeneratedExportedMacrosAssembler::IteratorCloseOnException(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
            iterator.object,
        );
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_T_1410::<HeapObject>(
            &raw mut (*this).base.base_CodeAssembler,
            Runtime::kReThrowWithMessage,
            TNode::<Object>::new_T::<Context>(context),
            TypedCodeAssemblerVariable::<Object>::value(var_exception),
            message,
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base_CodeAssembler);
        CodeStubAssembler::Bind(&raw mut (*this).base, exit);
    }
}

pub type BaseCollectionsAssembler_AddConstructorEntries_Mode = u32;
pub const kSlow: BaseCollectionsAssembler_AddConstructorEntries_Mode = 0;
pub const kFastJSArray: BaseCollectionsAssembler_AddConstructorEntries_Mode = 1;
pub const kFastCollection: BaseCollectionsAssembler_AddConstructorEntries_Mode = 2;

impl BaseCollectionsAssembler {
    /// Fast path for adding constructor entries.  Assumes the entries are a fast
    /// JS array (see CodeStubAssembler::BranchIfFastJSArray()).
    pub unsafe fn AddConstructorEntriesFromFastJSArray(
        this: *mut Self,
        mut variant: BaseCollectionsAssembler_Variant,
        mut context: TNode<Context>,
        native_context: TNode<Context>,
        mut collection: TNode<JSAny>,
        fast_jsarray: TNode<JSArray>,
        mut if_may_have_side_effects: *mut CodeAssemblerLabel,
        var_current_index: *mut TypedCodeAssemblerVariable<IntPtrT>,
    ) {
        let mut elements =
            CodeStubAssembler::LoadElements(&raw mut (*this).base, TNode::<JSObject>::new_T::<JSArray>(fast_jsarray));
        let elements_kind = CodeStubAssembler::LoadElementsKind(
            &raw mut (*this).base,
            TNode::<HeapObject>::new_T::<JSArray>(fast_jsarray),
        );
        let mut add_func = Self::GetInitialAddFunction(this, variant, native_context);
        let length = CodeStubAssembler::PositiveSmiUntag(
            &raw mut (*this).base,
            CodeStubAssembler::LoadFastJSArrayLength(&raw mut (*this).base, fast_jsarray),
        );
        rt::local!(exit, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(exit, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _exit = rt::guard(exit);
        rt::local!(if_doubles, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_doubles,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_doubles = rt::guard(if_doubles);
        rt::local!(if_smiorobjects, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_smiorobjects,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_smiorobjects = rt::guard(if_smiorobjects);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(length),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base_CodeAssembler,
                    0,
                )),
            )),
            exit,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsFastSmiOrTaggedElementsKind(
                &raw mut (*this).base,
                elements_kind,
            )),
            if_smiorobjects,
            if_doubles,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base, if_smiorobjects);
        let set_entry = BaseCollectionsAssembler_AddConstructorEntriesFromFastJSArray_Lambda_217 {
            this_: this,
            elements: &raw mut elements,
            variant: &raw mut variant,
            context: &raw mut context,
            collection: &raw mut collection,
            add_func: &raw mut add_func,
            if_may_have_side_effects: &raw mut if_may_have_side_effects,
        };
        // Instead of using the slower iteration protocol to iterate over the
        // elements, a fast loop is used.  This assumes that adding an element
        // to the collection does not call user code that could mutate the elements
        // or collection.
        {
            rt::temp!(t_1, __Cr_function_fn_dc6de);
            CodeStubAssembler::BuildFastLoop_IntPtrT_TypedCodeAssemblerVariable_IntPtrT_ref(
                &raw mut (*this).base,
                var_current_index,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                length,
                {
                    __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_a776f(t_1.p(), set_entry);
                    t_1.live()
                },
                1,
                CodeStubAssembler::kNoLoopUnrolling,
                code_stub_assembler_index_advance_mode::kPost,
            );
        }
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, exit);
        CodeStubAssembler::Bind(&raw mut (*this).base, if_doubles);
        // A Map constructor requires entries to be arrays (ex. [key, value]),
        // so a FixedDoubleArray can never succeed.
        if variant == Self::kMap || variant == Self::kWeakMap {
            let element = Self::LoadAndNormalizeFixedDoubleArrayElement(
                this,
                TNode::<HeapObject>::new_T::<FixedArrayBase>(elements),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
            );
            CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
                &raw mut (*this).base,
                context,
                message_template::kIteratorValueNotAnObject,
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_124fd(element),
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            );
        } else {
            let set_entry = BaseCollectionsAssembler_AddConstructorEntriesFromFastJSArray_Lambda_245 {
                this_: this,
                elements: &raw mut elements,
                variant: &raw mut variant,
                context: &raw mut context,
                collection: &raw mut collection,
                add_func: &raw mut add_func,
            };
            {
                rt::temp!(t_2, __Cr_function_fn_dc6de);
                CodeStubAssembler::BuildFastLoop_IntPtrT_TypedCodeAssemblerVariable_IntPtrT_ref(
                    &raw mut (*this).base,
                    var_current_index,
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0),
                    length,
                    {
                        __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_ebf14(t_2.p(), set_entry);
                        t_2.live()
                    },
                    1,
                    CodeStubAssembler::kNoLoopUnrolling,
                    code_stub_assembler_index_advance_mode::kPost,
                );
            }
            CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, exit);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base, exit);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssembler_AddConstructorEntriesFromFastJSArray_Lambda_217 {
    pub this_: *mut BaseCollectionsAssembler,
    pub elements: *mut TNode<FixedArrayBase>,
    pub variant: *mut BaseCollectionsAssembler_Variant,
    pub context: *mut TNode<Context>,
    pub collection: *mut TNode<JSAny>,
    pub add_func: *mut TNode<JSFunction>,
    pub if_may_have_side_effects: *mut *mut CodeAssemblerLabel,
}

impl BaseCollectionsAssembler_AddConstructorEntriesFromFastJSArray_Lambda_217 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        let element = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            BaseCollectionsAssembler::LoadAndNormalizeFixedArrayElement(
                (*this).this_,
                <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<
                    FixedArrayBase,
                >(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    *(*this).elements,
                    rt::EMPTY.as_ptr(),
                )),
                index,
            ),
            rt::EMPTY.as_ptr(),
        ));
        BaseCollectionsAssembler::AddConstructorEntry(
            (*this).this_,
            *(*this).variant,
            *(*this).context,
            *(*this).collection,
            TNode::<Object>::new_T::<JSFunction>(*(*this).add_func),
            element,
            *(*this).if_may_have_side_effects,
            std::ptr::null_mut::<CodeAssemblerLabel>(),
            std::ptr::null_mut::<TypedCodeAssemblerVariable<Object>>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssembler_AddConstructorEntriesFromFastJSArray_Lambda_245 {
    pub this_: *mut BaseCollectionsAssembler,
    pub elements: *mut TNode<FixedArrayBase>,
    pub variant: *mut BaseCollectionsAssembler_Variant,
    pub context: *mut TNode<Context>,
    pub collection: *mut TNode<JSAny>,
    pub add_func: *mut TNode<JSFunction>,
}

impl BaseCollectionsAssembler_AddConstructorEntriesFromFastJSArray_Lambda_245 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        let entry = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*(*this).this_).base.base_CodeAssembler,
            BaseCollectionsAssembler::LoadAndNormalizeFixedDoubleArrayElement(
                (*this).this_,
                TNode::<HeapObject>::new_T::<FixedArrayBase>(*(*this).elements),
                CodeAssembler::UncheckedCast::<IntPtrT, IntPtrT>(
                    &raw mut (*(*this).this_).base.base_CodeAssembler,
                    index,
                ),
            ),
            rt::EMPTY.as_ptr(),
        ));
        BaseCollectionsAssembler::AddConstructorEntry(
            (*this).this_,
            *(*this).variant,
            *(*this).context,
            *(*this).collection,
            TNode::<Object>::new_T::<JSFunction>(*(*this).add_func),
            entry,
            std::ptr::null_mut::<CodeAssemblerLabel>(),
            std::ptr::null_mut::<CodeAssemblerLabel>(),
            std::ptr::null_mut::<TypedCodeAssemblerVariable<Object>>(),
        );
    }
}

impl BaseCollectionsAssembler {
    /// Adds constructor entries to a collection using the iterator protocol.
    pub unsafe fn AddConstructorEntriesFromIterable(
        this: *mut Self,
        variant: BaseCollectionsAssembler_Variant,
        context: TNode<Context>,
        native_context: TNode<Context>,
        collection: TNode<JSAny>,
        iterable: TNode<JSAny>,
        if_exception: *mut CodeAssemblerLabel,
        var_iterator_object: *mut TypedCodeAssemblerVariable<JSReceiver>,
        var_exception: *mut TypedCodeAssemblerVariable<Object>,
    ) {
        rt::local!(exit, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(exit, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _exit = rt::guard(exit);
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(loop_, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _loop = rt::guard(loop_);
        let add_func = Self::GetAddFunction(this, variant, context, collection);
        rt::local!(iterator_assembler, IteratorBuiltinsAssembler);
        IteratorBuiltinsAssembler::ctor(
            iterator_assembler,
            CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
        );
        let _iterator_assembler = rt::guard(iterator_assembler);
        let iterator = IteratorBuiltinsAssembler::GetIterator(iterator_assembler, context, iterable);
        TypedCodeAssemblerVariable::<JSReceiver>::op_assign(var_iterator_object, iterator.object);
        let fast_iterator_result_map =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                    native_context,
                    Context::ITERATOR_RESULT_MAP_INDEX as i32,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base, loop_);
        let next = IteratorBuiltinsAssembler::IteratorStep(
            iterator_assembler,
            context,
            &raw const iterator,
            exit,
            __Cr_optional_15d95::<TNode<Map>>::__Cr_new_T_389_124fd(fast_iterator_result_map),
        );
        let next_value = IteratorBuiltinsAssembler::IteratorValue(
            iterator_assembler,
            context,
            next,
            __Cr_optional_15d95::<TNode<Map>>::__Cr_new_T_389_124fd(fast_iterator_result_map),
        );
        Self::AddConstructorEntry(
            this,
            variant,
            context,
            collection,
            add_func,
            next_value,
            std::ptr::null_mut::<CodeAssemblerLabel>(),
            if_exception,
            var_exception,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base, exit);
    }

    /// Gets root index for the name of the add/set function.
    pub unsafe fn GetAddFunctionNameIndex(this: *mut Self, variant: BaseCollectionsAssembler_Variant) -> RootIndex {
        match variant {
            Self::kMap | Self::kWeakMap => return root_index::kset_string,
            Self::kSet | Self::kWeakSet => return root_index::kadd_string,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Checks whether {collection}'s initial add/set function has been modified
    /// (depending on {variant}, loaded from {native_context}).
    pub unsafe fn GotoIfInitialAddFunctionModified(
        this: *mut Self,
        variant: BaseCollectionsAssembler_Variant,
        native_context: TNode<NativeContext>,
        collection: TNode<HeapObject>,
        if_modified: *mut CodeAssemblerLabel,
    ) {
        // TODO(jgruber): Investigate if this should also fall back to full prototype
        // verification.
        let mut property_to_check = PrototypeCheckAssembler_DescriptorIndexNameValue {
            descriptor_index: JSCollection::kAddFunctionDescriptorIndex,
            name_root_index: Self::GetAddFunctionNameIndex(this, variant),
            expected_value_context_index: BaseCollectionsAssembler_GotoIfInitialAddFunctionModified_kNoContextIndex,
        };
        rt::local!(prototype_check_assembler, PrototypeCheckAssembler);
        PrototypeCheckAssembler::ctor(
            prototype_check_assembler,
            CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
            BaseCollectionsAssembler_GotoIfInitialAddFunctionModified_flags,
            native_context,
            Self::GetInitialCollectionPrototype(
                this,
                variant,
                TNode::<Context>::new_T::<NativeContext>(native_context),
            ),
            base_Vector_02473::<PrototypeCheckAssembler_DescriptorIndexNameValue>::new_T_usize(
                &raw mut property_to_check,
                1,
            ),
        );
        let _prototype_check_assembler = rt::guard(prototype_check_assembler);
        let prototype =
            TNode::<HeapObject>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(CodeStubAssembler::LoadMapPrototype(
                &raw mut (*this).base,
                CodeStubAssembler::LoadMap(&raw mut (*this).base, collection),
            ));
        rt::local!(if_unmodified, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_unmodified,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_unmodified = rt::guard(if_unmodified);
        PrototypeCheckAssembler::CheckAndBranch(prototype_check_assembler, prototype, if_unmodified, if_modified);
        CodeStubAssembler::Bind(&raw mut (*this).base, if_unmodified);
    }
}

/// TODO(jgruber): Investigate if this should also fall back to full prototype
/// verification.
pub const BaseCollectionsAssembler_GotoIfInitialAddFunctionModified_flags: Flags<u32> =
    Flags::<u32, u32> { mask_: 1, _of: std::marker::PhantomData };

pub const BaseCollectionsAssembler_GotoIfInitialAddFunctionModified_kNoContextIndex: i32 = -1;

impl BaseCollectionsAssembler {
    /// Constructs a collection instance. Choosing a fast path when possible.
    pub unsafe fn AllocateJSCollection(
        this: *mut Self,
        context: TNode<Context>,
        constructor: TNode<JSFunction>,
        new_target: TNode<JSReceiver>,
    ) -> TNode<JSObject> {
        let is_target_unmodified = CodeStubAssembler::TaggedEqual(
            &raw mut (*this).base,
            TNode::<Union_Smi_Object_aab6>::new_T::<JSFunction>(constructor),
            TNode::<Union_Smi_Object_aab6>::new_T::<JSReceiver>(new_target),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e3caa.p() }),
        );
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<JSObject>>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<JSObject>>);
            __Cr_function_7c2b3::<TNode<JSObject>>::__Cr_ctor_Lambda_void_Lambda_647_9e6d1(
                t_1.p(),
                BaseCollectionsAssembler_AllocateJSCollection_Lambda_351 { this_: this, constructor },
            );
            CodeStubAssembler::Select::<JSObject, { PhiMachineRepresentationOf_JSObject }>(
                &raw mut (*this).base,
                is_target_unmodified,
                t_1.live(),
                {
                    __Cr_function_7c2b3::<TNode<JSObject>>::__Cr_ctor_Lambda_void_Lambda_647_4af73(
                        t_2.p(),
                        BaseCollectionsAssembler_AllocateJSCollection_Lambda_352 {
                            this_: this,
                            context,
                            constructor,
                            new_target,
                        },
                    );
                    t_2.live()
                },
                branch_hint::kNone,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssembler_AllocateJSCollection_Lambda_351 {
    pub this_: *mut BaseCollectionsAssembler,
    pub constructor: TNode<JSFunction>,
}

impl BaseCollectionsAssembler_AllocateJSCollection_Lambda_351 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSObject> {
        BaseCollectionsAssembler::AllocateJSCollectionFast((*this).this_, (*this).constructor)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssembler_AllocateJSCollection_Lambda_352 {
    pub this_: *mut BaseCollectionsAssembler,
    pub context: TNode<Context>,
    pub constructor: TNode<JSFunction>,
    pub new_target: TNode<JSReceiver>,
}

impl BaseCollectionsAssembler_AllocateJSCollection_Lambda_352 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<JSObject> {
        BaseCollectionsAssembler::AllocateJSCollectionSlow(
            (*this).this_,
            (*this).context,
            (*this).constructor,
            (*this).new_target,
        )
    }
}

impl BaseCollectionsAssembler {
    /// Fast path for constructing a collection instance if the constructor
    /// function has not been modified.
    pub unsafe fn AllocateJSCollectionFast(this: *mut Self, constructor: TNode<JSFunction>) -> TNode<JSObject> {
        let initial_map = <CodeAssembler_CheckedNode<Union_JSReceiver_Map_Tuple2_TheHole, true>>::to_TNode_Map(
            &mut CodeAssembler::Cast_T::<Union_JSReceiver_Map_Tuple2_TheHole>(
                &raw mut (*this).base.base_CodeAssembler,
                CodeStubAssembler::LoadJSFunctionPrototypeOrInitialMap(&raw mut (*this).base, constructor),
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeStubAssembler::AllocateJSObjectFromMap(
            &raw mut (*this).base,
            initial_map,
            __Cr_optional_15d95::<TNode<HeapObject>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<FixedArray>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
            CodeStubAssembler::kNoSlackTracking,
        )
    }

    /// Fallback for constructing a collection instance if the constructor function
    /// has been modified.
    pub unsafe fn AllocateJSCollectionSlow(
        this: *mut Self,
        context: TNode<Context>,
        constructor: TNode<JSFunction>,
        new_target: TNode<JSReceiver>,
    ) -> TNode<JSObject> {
        rt::local!(constructor_assembler, ConstructorBuiltinsAssembler);
        ConstructorBuiltinsAssembler::ctor(
            constructor_assembler,
            CodeAssembler::state(&raw mut (*this).base.base_CodeAssembler),
        );
        let _constructor_assembler = rt::guard(constructor_assembler);
        ConstructorBuiltinsAssembler::FastNewObject(constructor_assembler, context, constructor, new_target)
    }

    /// Main entry point for a collection constructor builtin.
    pub unsafe fn GenerateConstructor(
        this: *mut Self,
        variant: BaseCollectionsAssembler_Variant,
        constructor_function_name: Handle<String_>,
        new_target: TNode<Object>,
        argc: TNode<IntPtrT>,
        context: TNode<Context>,
    ) {
        let kIterableArg: i32 = 0;
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor_CodeStubAssembler_ptr_TNode_IntPtrT(args, &raw mut (*this).base, argc);
        let iterable = CodeStubArguments::GetOptionalArgumentValue(args, kIterableArg);
        rt::local!(if_undefined, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(if_undefined, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kDeferred);
        let _if_undefined = rt::guard(if_undefined);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                &raw mut (*this).base,
                new_target,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4fb95.p() }),
            )),
            if_undefined,
            goto_hint::kNone,
        );
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base, context);
        let collection = Self::AllocateJSCollection(
            this,
            context,
            Self::GetConstructor(this, variant, TNode::<Context>::new_T::<NativeContext>(native_context)),
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                new_target,
                rt::EMPTY.as_ptr(),
            )),
        );
        rt::local!(add_constructor_entries, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            add_constructor_entries,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _add_constructor_entries = rt::guard(add_constructor_entries);
        // The empty case.
        //
        // This is handled specially to simplify AddConstructorEntries, which is
        // complex and contains multiple fast paths.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsNullOrUndefined(
                &raw mut (*this).base,
                TNode::<Object>::new_T::<JSAny>(iterable),
            )),
            add_constructor_entries,
            goto_hint::kNone,
        );
        let table: TNode<HeapObject> = ((**(this as *const *const BaseCollectionsAssembler_vtable)).AllocateTable)(
            this,
            variant,
            rt::same_bytes(CodeAssembler::IntPtrConstant(&raw mut (*this).base.base_CodeAssembler, 0)),
        );
        CodeStubAssembler::StoreObjectField_TNode_Object(
            &raw mut (*this).base,
            TNode::<HeapObject>::new_T::<JSObject>(collection),
            Self::GetTableOffset(this, variant),
            TNode::<Object>::new_T::<HeapObject>(table),
        );
        CodeStubArguments::PopAndReturn(args, TNode::<JSAny>::new_T::<JSObject>(collection));
        CodeStubAssembler::Bind(&raw mut (*this).base, add_constructor_entries);
        Self::AddConstructorEntries(
            this,
            variant,
            context,
            native_context,
            TNode::<JSAnyNotSmi>::new_T::<JSObject>(collection),
            iterable,
        );
        CodeStubArguments::PopAndReturn(args, TNode::<JSAny>::new_T::<JSObject>(collection));
        CodeStubAssembler::Bind(&raw mut (*this).base, if_undefined);
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            &raw mut (*this).base,
            context,
            message_template::kConstructorNotFunction,
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<String_>(CodeAssembler::HeapConstantNoHole::<
                String_,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                constructor_function_name,
            )),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
    }

    /// Retrieves the collection function that adds an entry. `set` for Maps and
    /// `add` for Sets.
    pub unsafe fn GetAddFunction(
        this: *mut Self,
        variant: BaseCollectionsAssembler_Variant,
        context: TNode<Context>,
        collection: TNode<JSAny>,
    ) -> TNode<Object> {
        let add_func_name =
            Handle::<String_>::new_T_172::<InternalizedString>(if variant == Self::kMap || variant == Self::kWeakMap {
                FactoryBase::<Factory>::internal_set_string_62e8c(Isolate::factory(CodeAssembler::isolate(
                    &raw const (*this).base.base_CodeAssembler,
                )) as *mut FactoryBase<Factory>)
            } else {
                FactoryBase::<Factory>::internal_add_string_56ef9(Isolate::factory(CodeAssembler::isolate(
                    &raw const (*this).base.base_CodeAssembler,
                )) as *mut FactoryBase<Factory>)
            });
        let add_func = TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::GetProperty(
            &raw mut (*this).base,
            context,
            collection,
            Handle::<Name>::new_T_172::<String_>(add_func_name),
        ));
        rt::local!(exit, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(exit, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _exit = rt::guard(exit);
        rt::local!(if_notcallable, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_notcallable,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_notcallable = rt::guard(if_notcallable);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base,
                TNode::<MaybeObject>::new_T::<Object>(add_func),
            )),
            if_notcallable,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCallable(
                &raw mut (*this).base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    add_func,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            if_notcallable,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, exit);
        CodeStubAssembler::Bind(&raw mut (*this).base, if_notcallable);
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            &raw mut (*this).base,
            context,
            message_template::kPropertyNotFunction,
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_124fd(add_func),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<String_>(CodeAssembler::HeapConstantNoHole::<
                String_,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                add_func_name,
            )),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<JSAny>(collection),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base, exit);
        add_func
    }

    /// Retrieves the collection constructor function.
    pub unsafe fn GetConstructor(
        this: *mut Self,
        variant: BaseCollectionsAssembler_Variant,
        native_context: TNode<Context>,
    ) -> TNode<JSFunction> {
        let mut index: i32 = 0;
        match variant {
            Self::kMap => {
                index = Context::JS_MAP_FUN_INDEX as i32;
            }
            Self::kSet => {
                index = Context::JS_SET_FUN_INDEX as i32;
            }
            Self::kWeakMap => {
                index = Context::JS_WEAK_MAP_FUN_INDEX as i32;
            }
            Self::kWeakSet => {
                index = Context::JS_WEAK_SET_FUN_INDEX as i32;
            }
            _ => {}
        }
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                native_context,
                index,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    /// Retrieves the initial collection function that adds an entry. Should only
    /// be called when it is certain that a collection prototype's map hasn't been
    /// changed.
    pub unsafe fn GetInitialAddFunction(
        this: *mut Self,
        variant: BaseCollectionsAssembler_Variant,
        native_context: TNode<Context>,
    ) -> TNode<JSFunction> {
        let mut index: i32 = 0;
        match variant {
            Self::kMap => {
                index = Context::MAP_SET_INDEX as i32;
            }
            Self::kSet => {
                index = Context::SET_ADD_INDEX as i32;
            }
            Self::kWeakMap => {
                index = Context::WEAKMAP_SET_INDEX as i32;
            }
            Self::kWeakSet => {
                index = Context::WEAKSET_ADD_INDEX as i32;
            }
            _ => {}
        }
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSFunction(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                native_context,
                index,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    /// Retrieves the offset to access the backing table from the collection.
    pub unsafe fn GetTableOffset(this: *mut Self, variant: BaseCollectionsAssembler_Variant) -> i32 {
        match variant {
            Self::kMap => return offset_of!(JSMap, base.table_) as i32,
            Self::kSet => return offset_of!(JSSet, base.table_) as i32,
            Self::kWeakMap => return offset_of!(JSWeakMap, base.table_) as i32,
            Self::kWeakSet => return offset_of!(JSWeakSet, base.table_) as i32,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// https://tc39.es/ecma262/#sec-canbeheldweakly
    pub unsafe fn GotoIfCannotBeHeldWeakly(
        this: *mut Self,
        obj: TNode<Object>,
        if_cannot_be_held_weakly: *mut CodeAssemblerLabel,
    ) {
        rt::local!(check_symbol_key, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            check_symbol_key,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _check_symbol_key = rt::guard(check_symbol_key);
        rt::local!(end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(end, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _end = rt::guard(end);
        rt::local!(check_not_in_shared_space, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            check_not_in_shared_space,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _check_not_in_shared_space = rt::guard(check_not_in_shared_space);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base,
                TNode::<MaybeObject>::new_T::<Object>(obj),
            )),
            if_cannot_be_held_weakly,
            goto_hint::kNone,
        );
        let instance_type = CodeStubAssembler::LoadMapInstanceType(
            &raw mut (*this).base,
            CodeStubAssembler::LoadMap(
                &raw mut (*this).base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base_CodeAssembler,
                    obj,
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSReceiverInstanceType(
                &raw mut (*this).base,
                TNode::<Int32T>::new_T::<Uint16T>(instance_type),
            )),
            check_symbol_key,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsWasmObjectInstanceType(
                &raw mut (*this).base,
                TNode::<Int32T>::new_T::<Uint16T>(instance_type),
            )),
            check_not_in_shared_space,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, end);
        CodeStubAssembler::Bind(&raw mut (*this).base, check_not_in_shared_space);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsPageFlagSet(
                &raw mut (*this).base,
                CodeAssembler::BitcastTaggedToWord(&raw mut (*this).base.base_CodeAssembler, obj),
                MemoryChunk::IN_WRITABLE_SHARED_SPACE as i32,
            )),
            if_cannot_be_held_weakly,
            end,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base, check_symbol_key);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSymbolInstanceType(
                &raw mut (*this).base,
                TNode::<Int32T>::new_T::<Uint16T>(instance_type),
            )),
            if_cannot_be_held_weakly,
            goto_hint::kNone,
        );
        let flags = TorqueGeneratedExportedMacrosAssembler::LoadSymbolFlags(
            &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Symbol(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base_CodeAssembler,
                obj,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<Word32T>(CodeAssembler::Word32And(
                &raw mut (*this).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(flags),
                BitField_bool_3_1::base_kMask_5ca20 as i32,
            )),
            if_cannot_be_held_weakly,
            end,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base, end);
    }

    /// Gets the initial prototype map for given collection {variant}.
    pub unsafe fn GetInitialCollectionPrototype(
        this: *mut Self,
        variant: BaseCollectionsAssembler_Variant,
        native_context: TNode<Context>,
    ) -> TNode<Map> {
        let mut initial_prototype_index: i32 = 0;
        match variant {
            Self::kMap => {
                initial_prototype_index = Context::INITIAL_MAP_PROTOTYPE_MAP_INDEX as i32;
            }
            Self::kSet => {
                initial_prototype_index = Context::INITIAL_SET_PROTOTYPE_MAP_INDEX as i32;
            }
            Self::kWeakMap => {
                initial_prototype_index = Context::INITIAL_WEAKMAP_PROTOTYPE_MAP_INDEX as i32;
            }
            Self::kWeakSet => {
                initial_prototype_index = Context::INITIAL_WEAKSET_PROTOTYPE_MAP_INDEX as i32;
            }
            _ => {}
        }
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base_CodeAssembler,
            TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                &raw mut (*this).base.base_TorqueGeneratedExportedMacrosAssembler,
                native_context,
                initial_prototype_index,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    /// Determines whether the collection's prototype has been modified.
    pub unsafe fn HasInitialCollectionPrototype(
        this: *mut Self,
        variant: BaseCollectionsAssembler_Variant,
        native_context: TNode<Context>,
        collection: TNode<JSAny>,
    ) -> TNode<BoolT> {
        let collection_proto_map = CodeStubAssembler::LoadMap(
            &raw mut (*this).base,
            TNode::<HeapObject>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(CodeStubAssembler::LoadMapPrototype(
                &raw mut (*this).base,
                CodeStubAssembler::LoadMap(
                    &raw mut (*this).base,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base_CodeAssembler,
                        collection,
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            )),
        );
        CodeStubAssembler::TaggedEqual(
            &raw mut (*this).base,
            TNode::<Union_Smi_Object_aab6>::new_T::<Map>(collection_proto_map),
            TNode::<Union_Smi_Object_aab6>::new_T::<Map>(Self::GetInitialCollectionPrototype(
                this,
                variant,
                native_context,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f6b58.p() }),
        )
    }

    /// Loads an element from a fixed array.  If the element is the hole, returns
    /// `undefined`.
    pub unsafe fn LoadAndNormalizeFixedArrayElement(
        this: *mut Self,
        elements: TNode<FixedArray>,
        index: TNode<IntPtrT>,
    ) -> TNode<Object> {
        let element =
            CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(&raw mut (*this).base, elements, index, 0);
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<Object>>);
            rt::temp!(t_2, __Cr_function_7c2b3<TNode<Object>>);
            CodeStubAssembler::Select::<Object, { PhiMachineRepresentationOf_Object }>(
                &raw mut (*this).base,
                CodeStubAssembler::IsTheHole(
                    &raw mut (*this).base,
                    element,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b990a.p() }),
                ),
                {
                    __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_2cfb5(
                        t_1.p(),
                        BaseCollectionsAssembler_LoadAndNormalizeFixedArrayElement_Lambda_544 { this_: this },
                    );
                    t_1.live()
                },
                {
                    __Cr_function_7c2b3::<TNode<Object>>::__Cr_ctor_Lambda_void_Lambda_647_fc148(
                        t_2.p(),
                        BaseCollectionsAssembler_LoadAndNormalizeFixedArrayElement_Lambda_545 { element },
                    );
                    t_2.live()
                },
                branch_hint::kNone,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssembler_LoadAndNormalizeFixedArrayElement_Lambda_544 {
    pub this_: *mut BaseCollectionsAssembler,
}

impl BaseCollectionsAssembler_LoadAndNormalizeFixedArrayElement_Lambda_544 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<ReadOnly<Undefined>> {
        CodeStubAssembler::UndefinedConstant(&raw mut (*(*this).this_).base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssembler_LoadAndNormalizeFixedArrayElement_Lambda_545 {
    pub element: TNode<Object>,
}

impl BaseCollectionsAssembler_LoadAndNormalizeFixedArrayElement_Lambda_545 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Object> { (*this).element }
}

impl BaseCollectionsAssembler {
    /// Loads an element from a fixed double array.  If the element is the hole,
    /// returns `undefined`.
    pub unsafe fn LoadAndNormalizeFixedDoubleArrayElement(
        this: *mut Self,
        elements: TNode<HeapObject>,
        index: TNode<IntPtrT>,
    ) -> TNode<Object> {
        rt::local!(entry, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor::<{ PhiMachineRepresentationOf_Object }>(
            entry,
            &raw mut (*this).base.base_CodeAssembler,
        );
        let _entry = rt::guard(entry);
        rt::local!(if_hole_or_undefined, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_hole_or_undefined,
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_hole_or_undefined = rt::guard(if_hole_or_undefined);
        rt::local!(next, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(next, &raw mut (*this).base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _next = rt::guard(next);
        let element = CodeStubAssembler::LoadFixedDoubleArrayElement(
            &raw mut (*this).base,
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FixedDoubleArray(&mut CodeAssembler::Cast_T::<
                HeapObject,
            >(
                &raw mut (*this).base.base_CodeAssembler,
                elements,
                rt::EMPTY.as_ptr(),
            )),
            index,
            if_hole_or_undefined,
            if_hole_or_undefined,
            MachineType::Float64(),
        );
        // not hole
        TypedCodeAssemblerVariable::<Object>::op_assign(
            entry,
            TNode::<Object>::new_T::<HeapNumber>(CodeStubAssembler::AllocateHeapNumberWithValue(
                &raw mut (*this).base,
                element,
            )),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(&raw mut (*this).base, if_hole_or_undefined);
        TypedCodeAssemblerVariable::<Object>::op_assign(
            entry,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(&raw mut (*this).base)),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base_CodeAssembler, next);
        CodeStubAssembler::Bind(&raw mut (*this).base, next);
        TypedCodeAssemblerVariable::<Object>::value(entry)
    }
}

impl CollectionsBuiltinsAssembler {
    /// Builds code that finds OrderedHashTable entry for a key with hash code
    /// {hash} with using the comparison code generated by {key_compare}. The code
    /// jumps to {entry_found} if the key is found, or to {not_found} if the key
    /// was not found. In the {entry_found} branch, the variable
    /// entry_start_position will be bound to the index of the entry (relative to
    /// OrderedHashTable::kHashTableStartIndex).
    ///
    /// The {CollectionType} template parameter stands for the particular instance
    /// of OrderedHashTable, it should be OrderedHashMap or OrderedHashSet.
    pub unsafe fn FindOrderedHashTableEntry<
        CollectionType: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        this: *mut Self,
        table: TNode<CollectionType>,
        hash: TNode<Uint32T>,
        key_compare: *const __Cr_function_fn_490df,
        entry_start_position: *mut TypedCodeAssemblerVariable<IntPtrT>,
        entry_found: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) {
        // Get the index of the bucket.
        let number_of_buckets = CodeStubAssembler::PositiveSmiToUint32(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::UnsafeLoadFixedArrayElement(
                    &raw mut (*this).base.base,
                    TNode::<FixedArray>::new_T::<CollectionType>(table),
                    OrderedHashTable::<CollectionType, N>::NumberOfBucketsIndex::<L>(),
                    0,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        let bucket = CodeAssembler::Word32And_TNode_Uint32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            hash,
            CodeAssembler::Uint32Sub(
                &raw mut (*this).base.base.base_CodeAssembler,
                number_of_buckets,
                CodeAssembler::Uint32Constant(&raw mut (*this).base.base.base_CodeAssembler, 1),
            ),
        );
        let first_entry = CodeStubAssembler::SmiUntag(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
                    &raw mut (*this).base.base,
                    TNode::<FixedArray>::new_T::<CollectionType>(table),
                    CodeAssembler::Signed(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            TNode::<Word32T>::new_T::<Uint32T>(bucket),
                        )),
                    ),
                    OrderedHashTable::<CollectionType, N>::HashTableStartIndex::<L>().wrapping_mul(kTaggedSize),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        let number_of_buckets_intptr = CodeAssembler::Signed(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Uint32T>(number_of_buckets),
            )),
        );
        // Walk the bucket chain.
        rt::local!(if_key_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_found,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_found = rt::guard(if_key_found);
        let entry_start: TNode<IntPtrT>;
        {
            rt::local!(var_entry, TypedCodeAssemblerVariable<IntPtrT>);
            TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
                var_entry,
                first_entry,
                &raw mut (*this).base.base.base_CodeAssembler,
            );
            let _var_entry = rt::guard(var_entry);
            rt::local!(loop_, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
                loop_,
                &raw mut (*this).base.base.base_CodeAssembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin_: &[
                        var_entry as *mut CodeAssemblerVariable,
                        entry_start_position as *mut CodeAssemblerVariable,
                    ] as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 2,
                },
                CodeAssemblerLabel::kNonDeferred,
            );
            let _loop = rt::guard(loop_);
            rt::local!(continue_next_entry, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                continue_next_entry,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _continue_next_entry = rt::guard(continue_next_entry);
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, loop_);
            // If the entry index is the not-found sentinel, we are done.
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrEqual(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry)),
                    TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        kNotFound as isize,
                    )),
                )),
                not_found,
                goto_hint::kNone,
            );
            // Make sure the entry index is within range.
            // Compute the index of the entry relative to kHashTableStartIndex.
            entry_start = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::IntPtrMul_TNode_IntPtrT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry),
                    CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, M as isize),
                ),
                number_of_buckets_intptr,
            );
            // Load the key from the entry.
            let candidate_key = TNode::<Object>::new_T::<JSAny>(Self::UnsafeLoadKeyFromOrderedHashTableEntry::<
                CollectionType,
                N,
                L,
            >(this, table, entry_start));
            __Cr_function_fn_490df::call_TNode_Object(key_compare, candidate_key, if_key_found, continue_next_entry);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, continue_next_entry);
            // Load the index of the next entry in the bucket chain.
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_entry,
                CodeStubAssembler::SmiUntag(
                    &raw mut (*this).base.base,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
                            &raw mut (*this).base.base,
                            TNode::<FixedArray>::new_T::<CollectionType>(table),
                            entry_start,
                            OrderedHashTable::<CollectionType, N>::HashTableStartIndex::<L>()
                                .wrapping_add(K)
                                .wrapping_mul(kTaggedSize),
                        ),
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_key_found);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(entry_start_position, entry_start);
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, entry_found);
    }

    /// Generates code to store a new entry into {table}, connecting to the bucket
    /// chain, and updating the bucket head. {store_new_entry} is called to
    /// generate the code to store the payload (e.g., the key and value for
    /// OrderedHashMap).
    pub unsafe fn StoreOrderedHashTableNewEntry<
        CollectionType: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        this: *mut Self,
        table: TNode<CollectionType>,
        hash: TNode<IntPtrT>,
        number_of_buckets: TNode<IntPtrT>,
        occupancy: TNode<IntPtrT>,
        store_at_new_entry: *const __Cr_function_02e11<
            *const __policy_storage,
            *mut TNode<CollectionType>,
            *mut TNode<IntPtrT>,
        >,
    ) {
        let bucket = CodeAssembler::WordAnd_TNode_IntPtrT(
            &raw mut (*this).base.base.base_CodeAssembler,
            hash,
            CodeAssembler::IntPtrSub_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                number_of_buckets,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
            ),
        );
        let bucket_entry =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
                    &raw mut (*this).base.base,
                    TNode::<FixedArray>::new_T::<CollectionType>(table),
                    bucket,
                    OrderedHashTable::<CollectionType, N>::HashTableStartIndex::<L>().wrapping_mul(kTaggedSize),
                ),
                rt::EMPTY.as_ptr(),
            ));
        // Store the entry elements.
        let entry_start = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::IntPtrMul_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                occupancy,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, M as isize),
            ),
            number_of_buckets,
        );
        __Cr_function_02e11::<*const __policy_storage, *mut TNode<CollectionType>, *mut TNode<IntPtrT>>::__Cr_call_T_T_const_ad0fb(store_at_new_entry, table, entry_start);
        // Connect the element to the bucket chain.
        CodeStubAssembler::UnsafeStoreFixedArrayElement_TNode_FixedArray_TNode_IntPtrT_TNode_Smi_i32(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::new_T::<CollectionType>(table),
            entry_start,
            bucket_entry,
            kTaggedSize.wrapping_mul(OrderedHashTable::<CollectionType, N>::HashTableStartIndex::<L>().wrapping_add(K)),
        );
        // Update the bucket head.
        CodeStubAssembler::UnsafeStoreFixedArrayElement_TNode_FixedArray_TNode_IntPtrT_TNode_Smi_i32(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::new_T::<CollectionType>(table),
            bucket,
            CodeStubAssembler::SmiTag(&raw mut (*this).base.base, occupancy),
            OrderedHashTable::<CollectionType, N>::HashTableStartIndex::<L>().wrapping_mul(kTaggedSize),
        );
        // Bump the elements count.
        let number_of_elements =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<CollectionType>(table),
                    OrderedHashTable::<CollectionType, N>::NumberOfElementsOffset::<L>(),
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<CollectionType>(table),
            OrderedHashTable::<CollectionType, N>::NumberOfElementsOffset::<L>(),
            CodeStubAssembler::SmiAdd(
                &raw mut (*this).base.base,
                number_of_elements,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
            ),
        );
    }

    /// Load payload (key or value) from {table} at {entry}.
    pub unsafe fn LoadKeyFromOrderedHashTableEntry<CollectionType: Copy, const N: i32, const M: i32>(
        this: *mut Self,
        table: TNode<CollectionType>,
        entry: TNode<IntPtrT>,
        check_bounds: CheckBounds,
    ) -> TNode<JSAny> {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeStubAssembler::LoadFixedArrayElement_IntPtrT(
                &raw mut (*this).base.base,
                TNode::<FixedArray>::new_T::<CollectionType>(table),
                entry,
                kTaggedSize.wrapping_mul(OrderedHashTable::<CollectionType, N>::HashTableStartIndex::<M>()),
                check_bounds,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn UnsafeLoadKeyFromOrderedHashTableEntry<CollectionType: Copy, const N: i32, const M: i32>(
        this: *mut Self,
        table: TNode<CollectionType>,
        entry: TNode<IntPtrT>,
    ) -> TNode<JSAny> {
        Self::LoadKeyFromOrderedHashTableEntry::<CollectionType, N, M>(this, table, entry, check_bounds::kDebugOnly)
    }

    /// a helper function to unwrap a fast js collection and load its length.
    /// var_entries_table is a variable meant to store the unwrapped collection.
    /// var_number_of_elements is a variable meant to store the length of the
    /// unwrapped collection. the function jumps to if_not_fast_collection if the
    /// collection is not a fast js collection.
    pub unsafe fn GetEntriesIfFastCollectionOrIterable(
        this: *mut Self,
        variant: BaseCollectionsAssembler_Variant,
        initial_entries: TNode<Object>,
        context: TNode<Context>,
        var_entries_table: *mut TypedCodeAssemblerVariable<HeapObject>,
        var_number_of_elements: *mut TypedCodeAssemblerVariable<IntPtrT>,
        if_not_fast_collection: *mut CodeAssemblerLabel,
    ) {
        rt::local!(if_fast_js_set, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_fast_js_set,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_fast_js_set = rt::guard(if_fast_js_set);
        rt::local!(exit, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(exit, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _exit = rt::guard(exit);
        Self::BranchIfIterableWithOriginalValueSetIterator(
            this,
            initial_entries,
            context,
            if_fast_js_set,
            if_not_fast_collection,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_fast_js_set);
        TypedCodeAssemblerVariable::<HeapObject>::op_assign(
            var_entries_table,
            TNode::<HeapObject>::new_T::<OrderedHashSet>(Self::SetOrSetIteratorToSet(this, initial_entries)),
        );
        let size_smi = CodeStubAssembler::LoadObjectField_Smi(
            &raw mut (*this).base.base,
            TypedCodeAssemblerVariable::<HeapObject>::value(var_entries_table),
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElementsOffset::<{ OrderedHashMap::kPrefixSize }>(),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            var_number_of_elements,
            CodeStubAssembler::PositiveSmiUntag(&raw mut (*this).base.base, size_smi),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, exit);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, exit);
    }

    /// Adds constructor entries to a collection when constructing from a Set
    pub unsafe fn AddConstructorEntriesFromSet(
        this: *mut Self,
        collection: TNode<JSSet>,
        mut table: TNode<OrderedHashSet>,
    ) {
        let mut entry_table = CodeStubAssembler::LoadObjectField_OrderedHashSet(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<JSSet>(collection),
            BaseCollectionsAssembler::GetTableOffset(
                this as *mut BaseCollectionsAssembler,
                BaseCollectionsAssembler::kSet,
            ),
        );
        let number_of_buckets = CodeStubAssembler::PositiveSmiUntag(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::UnsafeLoadFixedArrayElement(
                    &raw mut (*this).base.base,
                    TNode::<FixedArray>::new_T::<OrderedHashSet>(table),
                    OrderedHashTable::<OrderedHashSet, 1>::NumberOfBucketsIndex::<{ OrderedHashSet::kPrefixSize }>(),
                    0,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        let number_of_elements = CodeStubAssembler::LoadAndUntagPositiveSmiObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<OrderedHashSet>(table),
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElementsOffset::<{ OrderedHashSet::kPrefixSize }>(),
        );
        let number_of_deleted_elements = CodeStubAssembler::PositiveSmiUntag(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<OrderedHashSet>(table),
                    OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElementsOffset::<
                        { OrderedHashSet::kPrefixSize },
                    >(),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        let used_capacity = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base.base_CodeAssembler,
            number_of_elements,
            number_of_deleted_elements,
        );
        let loop_bound = CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::IntPtrMul_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                used_capacity,
                CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 as isize,
                ),
            ),
            number_of_buckets,
        );
        let mut number_of_buckets_entry_table = CodeStubAssembler::PositiveSmiUntag(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::UnsafeLoadFixedArrayElement(
                    &raw mut (*this).base.base,
                    TNode::<FixedArray>::new_T::<OrderedHashSet>(entry_table),
                    OrderedHashTable::<OrderedHashSet, 1>::NumberOfBucketsIndex::<{ OrderedHashSet::kPrefixSize }>(),
                    0,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        rt::local!(entry_key, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor::<{ PhiMachineRepresentationOf_JSAny }>(
            entry_key,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _entry_key = rt::guard(entry_key);
        rt::local!(var_entry_table_occupancy, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_entry_table_occupancy,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_entry_table_occupancy = rt::guard(var_entry_table_occupancy);
        let loop_vars = ZoneVector::<*mut CodeAssemblerVariable>::new_T_Zone_ptr(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_entry_table_occupancy as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size_: 1,
            },
            CodeAssembler::zone(&raw const (*this).base.base.base_CodeAssembler),
        );
        rt::local!(exit, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(exit, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _exit = rt::guard(exit);
        let set_entry = CollectionsBuiltinsAssembler_AddConstructorEntriesFromSet_Lambda {
            entry_key,
            this_: this,
            table: &raw mut table,
            entry_table: &raw mut entry_table,
            number_of_buckets_entry_table: &raw mut number_of_buckets_entry_table,
            var_entry_table_occupancy,
        };
        // Instead of using the slower iteration protocol to iterate over the
        // elements, a fast loop is used.  This assumes that adding an element
        // to the collection does not call user code that could mutate the elements
        // or collection. The iteration is based on the layout of the ordered hash
        // table.
        {
            rt::temp!(t_1, __Cr_function_fn_dc6de);
            __Cr_function_fn_dc6de::__Cr_ctor_Lambda_void_Lambda_647_c626f(t_1.p(), set_entry);
            CodeStubAssembler::BuildFastLoop_IntPtrT_ZoneVector_CodeAssemblerVariable_ptr_ref_TNode_(
                &raw mut (*this).base.base,
                &raw const loop_vars,
                number_of_buckets,
                loop_bound,
                t_1.live(),
                OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9,
                CodeStubAssembler::kNoLoopUnrolling,
                code_stub_assembler_index_advance_mode::kPost,
            );
        }
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, exit);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, exit);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_AddConstructorEntriesFromSet_Lambda {
    pub entry_key: *mut TypedCodeAssemblerVariable<JSAny>,
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub table: *mut TNode<OrderedHashSet>,
    pub entry_table: *mut TNode<OrderedHashSet>,
    pub number_of_buckets_entry_table: *mut TNode<IntPtrT>,
    pub var_entry_table_occupancy: *mut TypedCodeAssemblerVariable<IntPtrT>,
}

impl CollectionsBuiltinsAssembler_AddConstructorEntriesFromSet_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: TNode<IntPtrT>) {
        TypedCodeAssemblerVariable::<JSAny>::op_assign(
            (*this).entry_key,
            CollectionsBuiltinsAssembler::UnsafeLoadKeyFromOrderedHashTableEntry::<
                OrderedHashSet,
                1,
                { OrderedHashSet::kPrefixSize },
            >((*this).this_, *(*this).table, index),
        );
        rt::local!(if_key_is_not_hole, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_is_not_hole,
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_is_not_hole = rt::guard(if_key_is_not_hole);
        rt::local!(continue_loop, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            continue_loop,
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _continue_loop = rt::guard(continue_loop);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsHashTableHole(
                &raw mut (*(*this).this_).base.base,
                TNode::<Object>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value((*this).entry_key)),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_89969.p() }),
            )),
            continue_loop,
            if_key_is_not_hole,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*(*this).this_).base.base, if_key_is_not_hole);
        CollectionsBuiltinsAssembler::AddNewToOrderedHashSet(
            (*this).this_,
            *(*this).entry_table,
            TypedCodeAssemblerVariable::<JSAny>::value((*this).entry_key),
            *(*this).number_of_buckets_entry_table,
            TypedCodeAssemblerVariable::<IntPtrT>::value((*this).var_entry_table_occupancy),
        );
        CodeStubAssembler::Increment_IntPtrT(&raw mut (*(*this).this_).base.base, (*this).var_entry_table_occupancy, 1);
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base.base_CodeAssembler, continue_loop);
        CodeStubAssembler::Bind(&raw mut (*(*this).this_).base.base, continue_loop);
    }
}

impl CollectionsBuiltinsAssembler {
    /// a helper to load constructor entries from a fast js collection.
    pub unsafe fn AddConstructorEntriesFromFastCollection(
        this: *mut Self,
        variant: BaseCollectionsAssembler_Variant,
        collection: TNode<HeapObject>,
        source_table: TNode<HeapObject>,
    ) {
        if variant == BaseCollectionsAssembler::kSet {
            Self::AddConstructorEntriesFromSet(
                this,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSSet_JSSet(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    collection,
                    rt::EMPTY.as_ptr(),
                )),
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_OrderedHashSet(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    source_table,
                    rt::EMPTY.as_ptr(),
                )),
            );
        }
    }

    pub unsafe fn AllocateJSCollectionIterator_JSMapIterator(
        this: *mut Self,
        context: TNode<Context>,
        map_index: i32,
        collection: TNode<HeapObject>,
    ) -> TNode<HeapObject> {
        let table = CodeStubAssembler::LoadObjectField(
            &raw mut (*this).base.base,
            collection,
            offset_of!(JSCollection, table_) as i32,
        );
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let iterator_map =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    map_index,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let iterator = CodeStubAssembler::AllocateInNewSpace(
            &raw mut (*this).base.base,
            JSCollectionIterator::kHeaderSize,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
        );
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(&raw mut (*this).base.base, iterator, iterator_map);
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSMapIterator, base.base.base.base.properties_or_hash_) as i32,
            root_index::kEmptyFixedArray,
        );
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSMapIterator, base.base.base.elements_) as i32,
            root_index::kEmptyFixedArray,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<Object, { internal_value_ba666 }>(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSMapIterator, base.base.table_) as i32,
            table,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSMapIterator, base.base.index_) as i32,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
        );
        iterator
    }

    pub unsafe fn AllocateJSCollectionIterator_JSSetIterator(
        this: *mut Self,
        context: TNode<Context>,
        map_index: i32,
        collection: TNode<HeapObject>,
    ) -> TNode<HeapObject> {
        let table = CodeStubAssembler::LoadObjectField(
            &raw mut (*this).base.base,
            collection,
            offset_of!(JSCollection, table_) as i32,
        );
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let iterator_map =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Map(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
                    &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                    TNode::<Context>::new_T::<NativeContext>(native_context),
                    map_index,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let iterator = CodeStubAssembler::AllocateInNewSpace(
            &raw mut (*this).base.base,
            JSCollectionIterator::kHeaderSize,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
        );
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(&raw mut (*this).base.base, iterator, iterator_map);
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSSetIterator, base.base.base.base.properties_or_hash_) as i32,
            root_index::kEmptyFixedArray,
        );
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSSetIterator, base.base.base.elements_) as i32,
            root_index::kEmptyFixedArray,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<Object, { internal_value_ba666 }>(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSSetIterator, base.base.table_) as i32,
            table,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSSetIterator, base.base.index_) as i32,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
        );
        iterator
    }

    pub unsafe fn AllocateTable(
        this: *mut Self,
        variant: BaseCollectionsAssembler_Variant,
        at_least_space_for: TNode<IntPtrT>,
    ) -> TNode<HeapObject> {
        if variant == BaseCollectionsAssembler::kMap {
            TNode::<HeapObject>::new_T::<OrderedHashMap>(CodeStubAssembler::AllocateOrderedHashMap(
                &raw mut (*this).base.base,
            ))
        } else {
            let capacity = CodeStubAssembler::HashTableComputeCapacity(&raw mut (*this).base.base, at_least_space_for);
            TNode::<HeapObject>::new_T::<OrderedHashSet>(CodeStubAssembler::AllocateOrderedHashSet_TNode_IntPtrT(
                &raw mut (*this).base.base,
                capacity,
            ))
        }
    }
}

impl Generate {
    pub unsafe fn MapConstructor(state: *mut CodeAssemblerState) {
        rt::local!(assembler, MapConstructorAssembler);
        MapConstructorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MapConstructor".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            767,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::MapConstructor);
        MapConstructorAssembler::GenerateMapConstructorImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapConstructorAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapConstructorAssembler_vtable {
    pub destroy: unsafe fn(*mut MapConstructorAssembler),
    pub delete: unsafe fn(*mut MapConstructorAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut MapConstructorAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut MapConstructorAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut MapConstructorAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for MapConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapConstructorAssembler) { MapConstructorAssembler::dtor(this) }
}

pub static MapConstructorAssembler_VTABLE: rt::Const<(rt::VTable<MapConstructorAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapConstructorAssembler_vtable {
            destroy: MapConstructorAssembler::dtor,
            delete: |p0| unsafe {
                MapConstructorAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl MapConstructorAssembler {
    pub unsafe fn GenerateMapConstructorImpl(this: *mut Self) {
        let new_target = Self::Parameter_Object(
            this,
            Builtin_MapConstructor_InterfaceDescriptor::kJSNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1c227.p() }),
        );
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(Self::UncheckedParameter_Int32T(
                this,
                Builtin_MapConstructor_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_MapConstructor_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4f370.p() }),
        );
        BaseCollectionsAssembler::GenerateConstructor(
            &raw mut (*this).base.base,
            BaseCollectionsAssembler::kMap,
            Handle::<String_>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_Map_string_7e09c(
                Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base.base.base_CodeAssembler))
                    as *mut FactoryBase<Factory>,
            )),
            new_target,
            argc,
            context,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MapConstructorAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_MapConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_MapConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_MapConstructor_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn SetConstructor(state: *mut CodeAssemblerState) {
        rt::local!(assembler, SetConstructorAssembler);
        SetConstructorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetConstructor".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            777,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::SetConstructor);
        SetConstructorAssembler::GenerateSetConstructorImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetConstructorAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetConstructorAssembler_vtable {
    pub destroy: unsafe fn(*mut SetConstructorAssembler),
    pub delete: unsafe fn(*mut SetConstructorAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut SetConstructorAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut SetConstructorAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut SetConstructorAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for SetConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetConstructorAssembler) { SetConstructorAssembler::dtor(this) }
}

pub static SetConstructorAssembler_VTABLE: rt::Const<(rt::VTable<SetConstructorAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetConstructorAssembler_vtable {
            destroy: SetConstructorAssembler::dtor,
            delete: |p0| unsafe {
                SetConstructorAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl SetConstructorAssembler {
    pub unsafe fn GenerateSetConstructorImpl(this: *mut Self) {
        let new_target = Self::Parameter_Object(
            this,
            Builtin_SetConstructor_InterfaceDescriptor::kJSNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_306c8.p() }),
        );
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(Self::UncheckedParameter_Int32T(
                this,
                Builtin_SetConstructor_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_SetConstructor_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7df76.p() }),
        );
        BaseCollectionsAssembler::GenerateConstructor(
            &raw mut (*this).base.base,
            BaseCollectionsAssembler::kSet,
            Handle::<String_>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_Set_string_a9856(
                Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base.base.base_CodeAssembler))
                    as *mut FactoryBase<Factory>,
            )),
            new_target,
            argc,
            context,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_SetConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_SetConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SetConstructorAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_SetConstructor_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl CollectionsBuiltinsAssembler {
    pub unsafe fn CallGetOrCreateHashRaw(this: *mut Self, key: TNode<HeapObject>) -> TNode<Smi> {
        let function_addr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base.base_CodeAssembler,
            ExternalReference::get_or_create_hash_raw(),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        let type_ptr = MachineType::Pointer();
        let type_tagged = MachineType::AnyTagged();
        let result = <CodeAssembler_CheckedNode<Object, false>>::to_TNode_Smi(&mut CodeAssembler::Cast(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_1647::<ExternalReference, HeapObject>(
                &raw mut (*this).base.base.base_CodeAssembler,
                function_addr.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(type_tagged),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(type_ptr, isolate_ptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<HeapObject>>(type_tagged, key),
            ),
            rt::EMPTY.as_ptr(),
        ));
        result
    }

    pub unsafe fn CallGetHashRaw(this: *mut Self, key: TNode<HeapObject>) -> TNode<Uint32T> {
        let function_addr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base.base_CodeAssembler,
            ExternalReference::orderedhashmap_gethash_raw(),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        let type_ptr = MachineType::Pointer();
        let type_tagged = MachineType::AnyTagged();
        let result = <CodeAssembler_CheckedNode<Object, false>>::to_TNode_Smi(&mut CodeAssembler::Cast(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_1647::<ExternalReference, HeapObject>(
                &raw mut (*this).base.base.base_CodeAssembler,
                function_addr.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(type_tagged),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(type_ptr, isolate_ptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<HeapObject>>(type_tagged, key),
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeStubAssembler::PositiveSmiToUint32(&raw mut (*this).base.base, result)
    }

    pub unsafe fn GetHash(this: *mut Self, key: TNode<HeapObject>) -> TNode<Uint32T> {
        rt::local!(var_hash, TypedCodeAssemblerVariable<Uint32T>);
        TypedCodeAssemblerVariable::<Uint32T>::ctor::<{ PhiMachineRepresentationOf }>(
            var_hash,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_hash = rt::guard(var_hash);
        rt::local!(if_receiver, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_receiver,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_receiver = rt::guard(if_receiver);
        rt::local!(if_other, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_other,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_other = rt::guard(if_other);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSReceiver(&raw mut (*this).base.base, key)),
            if_receiver,
            if_other,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_receiver);
        TypedCodeAssemblerVariable::<Uint32T>::op_assign(
            var_hash,
            CodeStubAssembler::LoadJSReceiverIdentityHash(
                &raw mut (*this).base.base,
                <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSReceiver(&mut CodeAssembler::Cast_T::<
                    HeapObject,
                >(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    key,
                    rt::EMPTY.as_ptr(),
                )),
                std::ptr::null_mut::<CodeAssemblerLabel>(),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_other);
        TypedCodeAssemblerVariable::<Uint32T>::op_assign(var_hash, Self::CallGetHashRaw(this, key));
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, done);
        TypedCodeAssemblerVariable::<Uint32T>::value(var_hash)
    }

    pub unsafe fn SameValueZeroSmi(
        this: *mut Self,
        key_smi: TNode<Smi>,
        candidate_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        // If the key is the same, we are done.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(candidate_key),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(key_smi),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_60ebb.p() }),
            )),
            if_same,
            goto_hint::kNone,
        );
        // If the candidate key is smi, then it must be different (because
        // we already checked for equality above).
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<Object>(candidate_key),
            )),
            if_not_same,
            goto_hint::kNone,
        );
        // If the candidate key is not smi, we still have to check if it is a
        // heap number with the same value.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    candidate_key,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            if_not_same,
            goto_hint::kNone,
        );
        let candidate_key_number = CodeStubAssembler::LoadHeapNumberValue(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                candidate_key,
                rt::EMPTY.as_ptr(),
            )),
        );
        let key_number = CodeStubAssembler::SmiToFloat64(&raw mut (*this).base.base, key_smi);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Float64Equal(
                &raw mut (*this).base.base.base_CodeAssembler,
                candidate_key_number,
                key_number,
            )),
            if_same,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, if_not_same);
    }

    pub unsafe fn BranchIfMapIteratorProtectorValid(
        this: *mut Self,
        if_true: *mut CodeAssemblerLabel,
        if_false: *mut CodeAssemblerLabel,
    ) {
        let protector_cell = CodeStubAssembler::MapIteratorProtectorConstant(&raw mut (*this).base.base);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<PropertyCell>(protector_cell),
                    offset_of!(PropertyCell, value_) as i32,
                )),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    Protectors::kProtectorValid,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8ee2e.p() }),
            )),
            if_true,
            if_false,
            branch_hint::kNone,
        );
    }

    /// Check whether |iterable| is a JS_MAP_KEY_ITERATOR_TYPE or
    /// JS_MAP_VALUE_ITERATOR_TYPE object that is not partially consumed and still
    /// has original iteration behavior.
    pub unsafe fn BranchIfIterableWithOriginalKeyOrValueMapIterator(
        this: *mut Self,
        iterator: TNode<Object>,
        context: TNode<Context>,
        if_true: *mut CodeAssemblerLabel,
        if_false: *mut CodeAssemblerLabel,
    ) {
        rt::local!(if_key_or_value_iterator, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_or_value_iterator,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_or_value_iterator = rt::guard(if_key_or_value_iterator);
        rt::local!(extra_checks, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            extra_checks,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _extra_checks = rt::guard(extra_checks);
        // Check if iterator is a keys or values JSMapIterator.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<Object>(iterator),
            )),
            if_false,
            goto_hint::kNone,
        );
        let iter_map = CodeStubAssembler::LoadMap(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                iterator,
                rt::EMPTY.as_ptr(),
            )),
        );
        let instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, iter_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint16T>(instance_type),
                instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
            )),
            if_key_or_value_iterator,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint16T>(instance_type),
                instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32,
            )),
            if_key_or_value_iterator,
            if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_key_or_value_iterator);
        // Check that the iterator is not partially consumed.
        let index = CodeStubAssembler::LoadObjectField(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                iterator,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSCollectionIterator, index_) as i32,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(index),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    0,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b691f.p() }),
            )),
            if_false,
            goto_hint::kNone,
        );
        Self::BranchIfMapIteratorProtectorValid(this, extra_checks, if_false);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, extra_checks);
        // Check if the iterator object has the original %MapIteratorPrototype%.
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let initial_map_iter_proto = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode::<Context>::new_T::<NativeContext>(native_context),
            Context::INITIAL_MAP_ITERATOR_PROTOTYPE_INDEX as i32,
        );
        let map_iter_proto = TNode::<HeapObject>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(
            CodeStubAssembler::LoadMapPrototype(&raw mut (*this).base.base, iter_map),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(map_iter_proto),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(initial_map_iter_proto),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a5355.p() }),
            )),
            if_false,
            goto_hint::kNone,
        );
        // Check if the original MapIterator prototype has the original
        // %IteratorPrototype%.
        let initial_iter_proto = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode::<Context>::new_T::<NativeContext>(native_context),
            Context::INITIAL_ITERATOR_PROTOTYPE_INDEX as i32,
        );
        let iter_proto =
            TNode::<HeapObject>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(CodeStubAssembler::LoadMapPrototype(
                &raw mut (*this).base.base,
                CodeStubAssembler::LoadMap(&raw mut (*this).base.base, map_iter_proto),
            ));
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(iter_proto),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(initial_iter_proto),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f842e.p() }),
            )),
            if_true,
            if_false,
            branch_hint::kNone,
        );
    }
}

pub unsafe fn BranchIfIterableWithOriginalKeyOrValueMapIterator(
    state: *mut CodeAssemblerState,
    iterable: TNode<Object>,
    context: TNode<Context>,
    if_true: *mut CodeAssemblerLabel,
    if_false: *mut CodeAssemblerLabel,
) {
    rt::local!(assembler, CollectionsBuiltinsAssembler);
    CollectionsBuiltinsAssembler::ctor(assembler, state);
    let _assembler = rt::guard(assembler);
    CollectionsBuiltinsAssembler::BranchIfIterableWithOriginalKeyOrValueMapIterator(
        assembler, iterable, context, if_true, if_false,
    );
}

impl CollectionsBuiltinsAssembler {
    pub unsafe fn BranchIfSetIteratorProtectorValid(
        this: *mut Self,
        if_true: *mut CodeAssemblerLabel,
        if_false: *mut CodeAssemblerLabel,
    ) {
        let protector_cell = CodeStubAssembler::SetIteratorProtectorConstant(&raw mut (*this).base.base);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<PropertyCell>(protector_cell),
                    offset_of!(PropertyCell, value_) as i32,
                )),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    Protectors::kProtectorValid,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aad65.p() }),
            )),
            if_true,
            if_false,
            branch_hint::kNone,
        );
    }

    /// Check whether |iterable| is a JS_SET_TYPE or JS_SET_VALUE_ITERATOR_TYPE
    /// object that still has original iteration behavior. In case of the iterator,
    /// the iterator also must not have been partially consumed.
    pub unsafe fn BranchIfIterableWithOriginalValueSetIterator(
        this: *mut Self,
        iterable: TNode<Object>,
        context: TNode<Context>,
        if_true: *mut CodeAssemblerLabel,
        if_false: *mut CodeAssemblerLabel,
    ) {
        rt::local!(if_set, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_set,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_set = rt::guard(if_set);
        rt::local!(if_value_iterator, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_value_iterator,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_value_iterator = rt::guard(if_value_iterator);
        rt::local!(check_protector, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            check_protector,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _check_protector = rt::guard(check_protector);
        rt::local!(var_result, TypedCodeAssemblerVariable<BoolT>);
        TypedCodeAssemblerVariable::<BoolT>::ctor::<{ PhiMachineRepresentationOf }>(
            var_result,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_result = rt::guard(var_result);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<Object>(iterable),
            )),
            if_false,
            goto_hint::kNone,
        );
        let iterable_map = CodeStubAssembler::LoadMap(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                iterable,
                rt::EMPTY.as_ptr(),
            )),
        );
        let instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, iterable_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint16T>(instance_type),
                instance_types::JS_SET_TYPE as i32,
            )),
            if_set,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint16T>(instance_type),
                instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32,
            )),
            if_value_iterator,
            if_false,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_set);
        // Check if the set object has the original Set prototype.
        let initial_set_proto = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode::<Context>::new_T::<NativeContext>(CodeStubAssembler::LoadNativeContext(
                &raw mut (*this).base.base,
                context,
            )),
            Context::INITIAL_SET_PROTOTYPE_INDEX as i32,
        );
        let set_proto = TNode::<HeapObject>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(
            CodeStubAssembler::LoadMapPrototype(&raw mut (*this).base.base, iterable_map),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(set_proto),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(initial_set_proto),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f0b7d.p() }),
            )),
            if_false,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, check_protector);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_value_iterator);
        // Check that the iterator is not partially consumed.
        let index = CodeStubAssembler::LoadObjectField(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                iterable,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSCollectionIterator, index_) as i32,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(index),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    0,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7a9ba.p() }),
            )),
            if_false,
            goto_hint::kNone,
        );
        // Check if the iterator object has the original SetIterator prototype.
        let native_context = CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context);
        let initial_set_iter_proto = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode::<Context>::new_T::<NativeContext>(native_context),
            Context::INITIAL_SET_ITERATOR_PROTOTYPE_INDEX as i32,
        );
        let set_iter_proto = TNode::<HeapObject>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(
            CodeStubAssembler::LoadMapPrototype(&raw mut (*this).base.base, iterable_map),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(set_iter_proto),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(initial_set_iter_proto),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_db506.p() }),
            )),
            if_false,
            goto_hint::kNone,
        );
        // Check if the original SetIterator prototype has the original
        // %IteratorPrototype%.
        let initial_iter_proto = TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell(
            &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
            TNode::<Context>::new_T::<NativeContext>(native_context),
            Context::INITIAL_ITERATOR_PROTOTYPE_INDEX as i32,
        );
        let iter_proto =
            TNode::<HeapObject>::new_T::<internal_Union_e13b5<JSReceiver, Null>>(CodeStubAssembler::LoadMapPrototype(
                &raw mut (*this).base.base,
                CodeStubAssembler::LoadMap(&raw mut (*this).base.base, set_iter_proto),
            ));
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(iter_proto),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(initial_iter_proto),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a0b4b.p() }),
            )),
            if_false,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, check_protector);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, check_protector);
        Self::BranchIfSetIteratorProtectorValid(this, if_true, if_false);
    }
}

pub unsafe fn BranchIfIterableWithOriginalValueSetIterator(
    state: *mut CodeAssemblerState,
    iterable: TNode<Object>,
    context: TNode<Context>,
    if_true: *mut CodeAssemblerLabel,
    if_false: *mut CodeAssemblerLabel,
) {
    rt::local!(assembler, CollectionsBuiltinsAssembler);
    CollectionsBuiltinsAssembler::ctor(assembler, state);
    let _assembler = rt::guard(assembler);
    CollectionsBuiltinsAssembler::BranchIfIterableWithOriginalValueSetIterator(
        assembler, iterable, context, if_true, if_false,
    );
}

impl CollectionsBuiltinsAssembler {
    /// A helper function to help extract the {table} from either a Set or
    /// SetIterator. The function has a side effect of marking the
    /// SetIterator (if SetIterator is passed) as exhausted.
    pub unsafe fn SetOrSetIteratorToSet(this: *mut Self, iterable: TNode<Object>) -> TNode<OrderedHashSet> {
        rt::local!(var_table, TypedCodeAssemblerVariable<OrderedHashSet>);
        TypedCodeAssemblerVariable::<OrderedHashSet>::ctor::<{ PhiMachineRepresentationOf_OrderedHashSet }>(
            var_table,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_table = rt::guard(var_table);
        rt::local!(if_set, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_set,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_set = rt::guard(if_set);
        rt::local!(if_iterator, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_iterator,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_iterator = rt::guard(if_iterator);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        let instance_type = CodeStubAssembler::LoadInstanceType(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                iterable,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint16T>(instance_type),
                instance_types::JS_SET_TYPE as i32,
            )),
            if_set,
            if_iterator,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_set);
        // {iterable} is a JSSet.
        TypedCodeAssemblerVariable::<OrderedHashSet>::op_assign(
            var_table,
            CodeStubAssembler::LoadObjectField_OrderedHashSet(
                &raw mut (*this).base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    iterable,
                    rt::EMPTY.as_ptr(),
                )),
                BaseCollectionsAssembler::GetTableOffset(
                    this as *mut BaseCollectionsAssembler,
                    BaseCollectionsAssembler::kSet,
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_iterator);
        // {iterable} is a JSSetIterator.
        // Transition the {iterable} table if necessary.
        let iterator = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSSetIterator_JSSetIterator(
            &mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                iterable,
                rt::EMPTY.as_ptr(),
            ),
        );
        let mut table = TNode::<OrderedHashSet>::new();
        let mut index = TNode::<IntPtrT>::new();
        let mut t_2 = Self::TransitionAndUpdate_JSSetIterator_OrderedHashSet(this, iterator);
        tuple_a65e::op_assign_77bd(&mut tie_48a3(&raw mut table, &raw mut index), &raw mut t_2);
        TypedCodeAssemblerVariable::<OrderedHashSet>::op_assign(var_table, table);
        // Set the {iterable} to exhausted if it's an iterator.
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<JSSetIterator>(iterator),
            offset_of!(JSCollectionIterator, table_) as i32,
            root_index::kEmptyOrderedHashSet,
        );
        let number_of_elements = CodeStubAssembler::LoadAndUntagPositiveSmiObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<OrderedHashSet>(table),
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElementsOffset::<{ OrderedHashSet::kPrefixSize }>(),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<JSSetIterator>(iterator),
            offset_of!(JSCollectionIterator, index_) as i32,
            CodeStubAssembler::SmiTag(&raw mut (*this).base.base, number_of_elements),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, done);
        TypedCodeAssemblerVariable::<OrderedHashSet>::value(var_table)
    }

    /// Create a JSArray with PACKED_ELEMENTS kind from a Map.prototype.keys() or
    /// Map.prototype.values() iterator. The iterator is assumed to satisfy
    /// IterableWithOriginalKeyOrValueMapIterator. This function will skip the
    /// iterator and iterate directly on the underlying hash table. In the end it
    /// will update the state of the iterator to 'exhausted'.
    pub unsafe fn MapIteratorToList(
        this: *mut Self,
        context: TNode<Context>,
        iterator: TNode<JSMapIterator>,
    ) -> TNode<JSArray> {
        // Transition the {iterator} table if necessary.
        let mut table = TNode::<OrderedHashMap>::new();
        let mut index = TNode::<IntPtrT>::new();
        let mut t_2 = Self::TransitionAndUpdate_JSMapIterator_OrderedHashMap(this, iterator);
        tuple_6058::op_assign_36a8(&mut tie_0742(&raw mut table, &raw mut index), &raw mut t_2);
        let size_smi = CodeStubAssembler::LoadObjectField_Smi(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<OrderedHashMap>(table),
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElementsOffset::<{ OrderedHashMap::kPrefixSize }>(),
        );
        let size = CodeStubAssembler::PositiveSmiUntag(&raw mut (*this).base.base, size_smi);
        let kind = PACKED_ELEMENTS;
        let array_map = CodeStubAssembler::LoadJSArrayElementsMap(
            &raw mut (*this).base.base,
            kind,
            CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context),
        );
        let array = CodeStubAssembler::internal_AllocateJSArray_ElementsKind_TNode_Map_TNode_IntPtrT_TNode_Smi__cac9a(
            &raw mut (*this).base.base,
            kind,
            array_map,
            size,
            size_smi,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
        );
        let elements =
            <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<
                FixedArrayBase,
            >(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadElements(&raw mut (*this).base.base, TNode::<JSObject>::new_T::<JSArray>(array)),
                rt::EMPTY.as_ptr(),
            ));
        let first_element_offset: i32 = 7;
        let first_to_element_offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
            &raw mut (*this).base.base,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            kind,
            0,
        );
        rt::local!(var_offset, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_offset,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                first_to_element_offset,
                CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    first_element_offset as isize,
                ),
            ),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_offset = rt::guard(var_offset);
        rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_index,
            index,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_index = rt::guard(var_index);
        let vars = ZoneVector::<*mut CodeAssemblerVariable>::new_T_Zone_ptr(
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_index as *mut CodeAssemblerVariable, var_offset as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssembler::zone(&raw const (*this).base.base.base_CodeAssembler),
        );
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            done,
            &raw mut (*this).base.base.base_CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_index as *mut CodeAssemblerVariable] as *const [*mut CodeAssemblerVariable; 1]
                    as *const *mut CodeAssemblerVariable,
                __size_: 1,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(done);
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_ZoneVector_CodeAssemblerVariable_ptr_ref(
            loop_,
            &raw mut (*this).base.base.base_CodeAssembler,
            &raw const vars,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        rt::local!(continue_loop, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_ZoneVector_CodeAssemblerVariable_ptr_ref(
            continue_loop,
            &raw mut (*this).base.base.base_CodeAssembler,
            &raw const vars,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _continue_loop = rt::guard(continue_loop);
        rt::local!(write_key, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_ZoneVector_CodeAssemblerVariable_ptr_ref(
            write_key,
            &raw mut (*this).base.base.base_CodeAssembler,
            &raw const vars,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _write_key = rt::guard(write_key);
        rt::local!(write_value, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_ZoneVector_CodeAssemblerVariable_ptr_ref(
            write_value,
            &raw mut (*this).base.base.base_CodeAssembler,
            &raw const vars,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _write_value = rt::guard(write_value);
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, loop_);
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<Object>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut cur_index = TNode::<IntPtrT>::new();
        let mut t_4 = Self::NextSkipHashTableHoles_OrderedHashMap(
            this,
            table,
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
            done,
        );
        tuple_TNode_Object_ref_472e::op_assign_TNode_JSAny_845c(
            &mut tie_TNode_Object_b16a(&raw mut entry_key, &raw mut entry_start_position, &raw mut cur_index),
            &raw mut t_4,
        );
        // Decide to write key or value.
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint16T>(CodeStubAssembler::LoadInstanceType(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<JSMapIterator>(iterator),
                )),
                instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
            )),
            write_key,
            write_value,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, write_key);
        CodeAssembler::Store_Node_ptr(
            &raw mut (*this).base.base.base_CodeAssembler,
            elements.to_Node_ptr(),
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_Node_ptr(),
            entry_key.to_Node_ptr(),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, continue_loop);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, write_value);
        let entry_value = TNode::<Object>::new_T::<Union_Smi_HeapNumber_bc61>(
            Self::UnsafeLoadValueFromOrderedHashMapEntry(this, table, entry_start_position),
        );
        CodeAssembler::Store_Node_ptr(
            &raw mut (*this).base.base.base_CodeAssembler,
            elements.to_Node_ptr(),
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_Node_ptr(),
            entry_value.to_Node_ptr(),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, continue_loop);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, continue_loop);
        // Increment the array offset and continue the loop to the next entry.
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(var_index, cur_index);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            var_offset,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, kTaggedSize as isize),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, done);
        // Set the {iterator} to exhausted.
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<JSMapIterator>(iterator),
            offset_of!(JSCollectionIterator, table_) as i32,
            root_index::kEmptyOrderedHashMap,
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<JSMapIterator>(iterator),
            offset_of!(JSCollectionIterator, index_) as i32,
            CodeStubAssembler::SmiTag(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
            ),
        );
        CodeAssembler::UncheckedCast::<JSArray, JSArray>(&raw mut (*this).base.base.base_CodeAssembler, array)
    }
}

impl Generate {
    pub unsafe fn MapIteratorToList(state: *mut CodeAssemblerState) {
        rt::local!(assembler, MapIteratorToListAssembler);
        MapIteratorToListAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MapIteratorToList".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1120,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::MapIteratorToList);
        MapIteratorToListAssembler::GenerateMapIteratorToListImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapIteratorToListAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapIteratorToListAssembler_vtable {
    pub destroy: unsafe fn(*mut MapIteratorToListAssembler),
    pub delete: unsafe fn(*mut MapIteratorToListAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut MapIteratorToListAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut MapIteratorToListAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut MapIteratorToListAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for MapIteratorToListAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapIteratorToListAssembler) { MapIteratorToListAssembler::dtor(this) }
}

pub static MapIteratorToListAssembler_VTABLE: rt::Const<(rt::VTable<MapIteratorToListAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapIteratorToListAssembler_vtable {
            destroy: MapIteratorToListAssembler::dtor,
            delete: |p0| unsafe {
                MapIteratorToListAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl MapIteratorToListAssembler {
    pub unsafe fn GenerateMapIteratorToListImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            MapIteratorToListDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b7895.p() }),
        );
        let iterator = Self::Parameter_JSMapIterator(
            this,
            MapIteratorToListDescriptor::kSource,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_20b25.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSArray>(CollectionsBuiltinsAssembler::MapIteratorToList(
                this as *mut CollectionsBuiltinsAssembler,
                context,
                iterator,
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MapIteratorToListAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: MapIteratorToListDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSMapIterator(
        this: *mut Self,
        index: MapIteratorToListDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSMapIterator> {
        CodeAssembler::Parameter_JSMapIterator(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl CollectionsBuiltinsAssembler {
    /// Create a JSArray with PACKED_ELEMENTS kind from a Set.prototype.keys() or
    /// Set.prototype.values() iterator, or a Set. The |iterable| is assumed to
    /// satisfy IterableWithOriginalValueSetIterator. This function will skip the
    /// iterator and iterate directly on the underlying hash table. In the end, if
    /// |iterable| is an iterator, it will update the state of the iterator to
    /// 'exhausted'.
    pub unsafe fn SetOrSetIteratorToList(
        this: *mut Self,
        context: TNode<Context>,
        iterable: TNode<HeapObject>,
    ) -> TNode<JSArray> {
        let table = Self::SetOrSetIteratorToSet(this, TNode::<Object>::new_T::<HeapObject>(iterable));
        let size_smi = CodeStubAssembler::LoadObjectField_Smi(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<OrderedHashSet>(table),
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElementsOffset::<{ OrderedHashMap::kPrefixSize }>(),
        );
        let size = CodeStubAssembler::PositiveSmiUntag(&raw mut (*this).base.base, size_smi);
        let kind = PACKED_ELEMENTS;
        let array_map = CodeStubAssembler::LoadJSArrayElementsMap(
            &raw mut (*this).base.base,
            kind,
            CodeStubAssembler::LoadNativeContext(&raw mut (*this).base.base, context),
        );
        let array = CodeStubAssembler::internal_AllocateJSArray_ElementsKind_TNode_Map_TNode_IntPtrT_TNode_Smi__cac9a(
            &raw mut (*this).base.base,
            kind,
            array_map,
            size,
            size_smi,
            <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
        );
        let elements =
            <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<
                FixedArrayBase,
            >(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadElements(&raw mut (*this).base.base, TNode::<JSObject>::new_T::<JSArray>(array)),
                rt::EMPTY.as_ptr(),
            ));
        let first_element_offset: i32 = 7;
        let first_to_element_offset = CodeStubAssembler::ElementOffsetFromIndex::<IntPtrT>(
            &raw mut (*this).base.base,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            kind,
            0,
        );
        rt::local!(var_offset, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_offset,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                first_to_element_offset,
                CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    first_element_offset as isize,
                ),
            ),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_offset = rt::guard(var_offset);
        rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_index,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_index = rt::guard(var_index);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            loop_,
            &raw mut (*this).base.base.base_CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_index as *mut CodeAssemblerVariable, var_offset as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, loop_);
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<Object>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut cur_index = TNode::<IntPtrT>::new();
        let mut t_2 = Self::NextSkipHashTableHoles_OrderedHashSet(
            this,
            table,
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
            done,
        );
        tuple_TNode_Object_ref_472e::op_assign_TNode_JSAny_845c(
            &mut tie_TNode_Object_b16a(&raw mut entry_key, &raw mut entry_start_position, &raw mut cur_index),
            &raw mut t_2,
        );
        CodeAssembler::Store_Node_ptr(
            &raw mut (*this).base.base.base_CodeAssembler,
            elements.to_Node_ptr(),
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset).to_Node_ptr(),
            entry_key.to_Node_ptr(),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(var_index, cur_index);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            var_offset,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_offset),
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, kTaggedSize as isize),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, done);
        CodeAssembler::UncheckedCast::<JSArray, JSArray>(&raw mut (*this).base.base.base_CodeAssembler, array)
    }
}

impl Generate {
    pub unsafe fn SetOrSetIteratorToList(state: *mut CodeAssemblerState) {
        rt::local!(assembler, SetOrSetIteratorToListAssembler);
        SetOrSetIteratorToListAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetOrSetIteratorToList".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1171,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::SetOrSetIteratorToList);
        SetOrSetIteratorToListAssembler::GenerateSetOrSetIteratorToListImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOrSetIteratorToListAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetOrSetIteratorToListAssembler_vtable {
    pub destroy: unsafe fn(*mut SetOrSetIteratorToListAssembler),
    pub delete: unsafe fn(*mut SetOrSetIteratorToListAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut SetOrSetIteratorToListAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut SetOrSetIteratorToListAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut SetOrSetIteratorToListAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for SetOrSetIteratorToListAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetOrSetIteratorToListAssembler) { SetOrSetIteratorToListAssembler::dtor(this) }
}

pub static SetOrSetIteratorToListAssembler_VTABLE: rt::Const<(rt::VTable<SetOrSetIteratorToListAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetOrSetIteratorToListAssembler_vtable {
            destroy: SetOrSetIteratorToListAssembler::dtor,
            delete: |p0| unsafe {
                SetOrSetIteratorToListAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl SetOrSetIteratorToListAssembler {
    pub unsafe fn GenerateSetOrSetIteratorToListImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            SetOrSetIteratorToListDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7f47e.p() }),
        );
        let object = Self::Parameter_HeapObject(
            this,
            SetOrSetIteratorToListDescriptor::kSource,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b61b1.p() }),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSArray>(CollectionsBuiltinsAssembler::SetOrSetIteratorToList(
                this as *mut CollectionsBuiltinsAssembler,
                context,
                object,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: SetOrSetIteratorToListDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_HeapObject(
        this: *mut Self,
        index: SetOrSetIteratorToListDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<HeapObject> {
        CodeAssembler::Parameter_HeapObject(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SetOrSetIteratorToListAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl CollectionsBuiltinsAssembler {
    pub unsafe fn ComputeUnseededHash(this: *mut Self, key: TNode<IntPtrT>) -> TNode<Word32T> {
        // Must match v8::base::hash32 followed by the kSmiHashMask mask (i.e. the
        // body of SmiHash32 in utils.h). We use rapidhash "mum" on 64-bit targets;
        // on 32-bit targets the Turboshaft ia32 backend has no 64-bit integer
        // instruction selection, so we keep Wang's 32-bit mixer.

        let k = CodeAssembler::ChangeUint32ToUint64(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::TruncateIntPtrToInt32(
                &raw mut (*this).base.base,
                key,
            )),
        );
        let a = CodeAssembler::Word64Xor(
            &raw mut (*this).base.base.base_CodeAssembler,
            k,
            CodeAssembler::Uint64Constant(&raw mut (*this).base.base.base_CodeAssembler, kRapidhashSecret1),
        );
        let b = CodeAssembler::Word64Xor(
            &raw mut (*this).base.base.base_CodeAssembler,
            k,
            CodeAssembler::Uint64Constant(&raw mut (*this).base.base.base_CodeAssembler, kRapidhashSecret2),
        );
        let lo = CodeAssembler::Uint64Mul(&raw mut (*this).base.base.base_CodeAssembler, a, b);
        let hi = CodeAssembler::Uint64MulHigh(&raw mut (*this).base.base.base_CodeAssembler, a, b);
        let hash = CodeStubAssembler::TruncateWord64ToWord32(
            &raw mut (*this).base.base,
            TNode::<Word64T>::new_T::<Uint64T>(CodeAssembler::Word64Xor(
                &raw mut (*this).base.base.base_CodeAssembler,
                lo,
                hi,
            )),
        );
        CodeAssembler::Word32And_TNode_Word32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            hash,
            TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                &raw mut (*this).base.base.base_CodeAssembler,
                kSmiHashMask as i32,
            )),
        )
    }

    /// Specialization for Smi.
    /// The {result} variable will contain the entry index if the key was found,
    /// or the hash code otherwise.
    pub unsafe fn FindOrderedHashTableEntryForSmiKey_OrderedHashMap(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        mut smi_key: TNode<Smi>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        entry_found: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) {
        let key_untagged = CodeStubAssembler::SmiUntag(&raw mut (*this).base.base, smi_key);
        let hash = CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            Self::ComputeUnseededHash(this, key_untagged),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            result,
            CodeAssembler::Signed(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(hash),
                )),
            ),
        );
        {
            rt::temp!(t_1, __Cr_function_fn_490df);
            __Cr_function_fn_490df::__Cr_ctor_Lambda_void_Lambda_647_4854a(
                t_1.p(),
                CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForSmiKey_Lambda::<OrderedHashMap> {
                    this_: this,
                    smi_key: &raw mut smi_key,
                    _of: std::marker::PhantomData,
                },
            );
            Self::FindOrderedHashTableEntry::<
                OrderedHashMap,
                2,
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashMap::kPrefixSize },
            >(this, table, hash, t_1.live(), result, entry_found, not_found);
        }
    }

    pub unsafe fn FindOrderedHashTableEntryForSmiKey_OrderedHashSet(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        mut smi_key: TNode<Smi>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        entry_found: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) {
        let key_untagged = CodeStubAssembler::SmiUntag(&raw mut (*this).base.base, smi_key);
        let hash = CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            Self::ComputeUnseededHash(this, key_untagged),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            result,
            CodeAssembler::Signed(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(hash),
                )),
            ),
        );
        {
            rt::temp!(t_1, __Cr_function_fn_490df);
            __Cr_function_fn_490df::__Cr_ctor_Lambda_void_Lambda_647_2b7b9(
                t_1.p(),
                CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForSmiKey_Lambda::<OrderedHashSet> {
                    this_: this,
                    smi_key: &raw mut smi_key,
                    _of: std::marker::PhantomData,
                },
            );
            Self::FindOrderedHashTableEntry::<
                OrderedHashSet,
                1,
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashSet::kPrefixSize },
            >(this, table, hash, t_1.live(), result, entry_found, not_found);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForSmiKey_Lambda<CollectionType> {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub smi_key: *mut TNode<Smi>,
    pub _of: std::marker::PhantomData<CollectionType>,
}

impl<CollectionType: Copy> CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForSmiKey_Lambda<CollectionType> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        other_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        CollectionsBuiltinsAssembler::SameValueZeroSmi(
            (*this).this_,
            *(*this).smi_key,
            other_key,
            if_same,
            if_not_same,
        );
    }
}

impl CollectionsBuiltinsAssembler {
    /// Specialization for string.
    /// The {result} variable will contain the entry index if the key was found,
    /// or the hash code otherwise.
    pub unsafe fn FindOrderedHashTableEntryForStringKey_OrderedHashMap(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        mut key_tagged: TNode<String_>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        entry_found: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) {
        let hash = CodeStubAssembler::LoadNameHashAssumeComputed(
            &raw mut (*this).base.base,
            TNode::<Name>::new_T::<String_>(key_tagged),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            result,
            CodeAssembler::Signed(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(hash),
                )),
            ),
        );
        {
            rt::temp!(t_1, __Cr_function_fn_490df);
            __Cr_function_fn_490df::__Cr_ctor_Lambda_void_Lambda_647_83a08(
                t_1.p(),
                CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForStringKey_Lambda::<OrderedHashMap> {
                    this_: this,
                    key_tagged: &raw mut key_tagged,
                    _of: std::marker::PhantomData,
                },
            );
            Self::FindOrderedHashTableEntry::<
                OrderedHashMap,
                2,
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashMap::kPrefixSize },
            >(this, table, hash, t_1.live(), result, entry_found, not_found);
        }
    }

    pub unsafe fn FindOrderedHashTableEntryForStringKey_OrderedHashSet(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        mut key_tagged: TNode<String_>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        entry_found: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) {
        let hash = CodeStubAssembler::LoadNameHashAssumeComputed(
            &raw mut (*this).base.base,
            TNode::<Name>::new_T::<String_>(key_tagged),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            result,
            CodeAssembler::Signed(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(hash),
                )),
            ),
        );
        {
            rt::temp!(t_1, __Cr_function_fn_490df);
            __Cr_function_fn_490df::__Cr_ctor_Lambda_void_Lambda_647_d6b56(
                t_1.p(),
                CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForStringKey_Lambda::<OrderedHashSet> {
                    this_: this,
                    key_tagged: &raw mut key_tagged,
                    _of: std::marker::PhantomData,
                },
            );
            Self::FindOrderedHashTableEntry::<
                OrderedHashSet,
                1,
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashSet::kPrefixSize },
            >(this, table, hash, t_1.live(), result, entry_found, not_found);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForStringKey_Lambda<CollectionType> {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key_tagged: *mut TNode<String_>,
    pub _of: std::marker::PhantomData<CollectionType>,
}

impl CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForStringKey_Lambda<OrderedHashMap> {
    #[inline]
    pub unsafe fn internal_call_TNode_Object_CodeAssemblerLabel_ptr_CodeAssembl_61429(
        this: *const Self,
        other_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*(*this).this_).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<String_>(*(*this).key_tagged),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(other_key),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_44983.p() }),
            )),
            if_same,
            if_not_same,
            branch_hint::kNone,
        );
    }
}

impl CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForStringKey_Lambda<OrderedHashSet> {
    #[inline]
    pub unsafe fn internal_call_TNode_Object_CodeAssemblerLabel_ptr_CodeAssembl_97623(
        this: *const Self,
        other_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*(*this).this_).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<String_>(*(*this).key_tagged),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(other_key),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_130e4.p() }),
            )),
            if_same,
            if_not_same,
            branch_hint::kNone,
        );
    }
}

impl CollectionsBuiltinsAssembler {
    pub unsafe fn FindOrderedHashTableEntryForHeapNumberKey_OrderedHashMap(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        key_heap_number: TNode<HeapNumber>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        entry_found: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) {
        let hash = Self::CallGetHashRaw(this, TNode::<HeapObject>::new_T::<HeapNumber>(key_heap_number));
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            result,
            CodeAssembler::Signed(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(hash),
                )),
            ),
        );
        let key_float = CodeStubAssembler::LoadHeapNumberValue(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<HeapNumber>(key_heap_number),
        );
        {
            rt::temp!(t_1, __Cr_function_fn_490df);
            __Cr_function_fn_490df::__Cr_ctor_Lambda_void_Lambda_647_fa74e(
                t_1.p(),
                CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForHeapNumberKey_Lambda::<OrderedHashMap> {
                    this_: this,
                    key_float: &raw const key_float,
                    _of: std::marker::PhantomData,
                },
            );
            Self::FindOrderedHashTableEntry::<
                OrderedHashMap,
                2,
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashMap::kPrefixSize },
            >(this, table, hash, t_1.live(), result, entry_found, not_found);
        }
    }

    pub unsafe fn FindOrderedHashTableEntryForHeapNumberKey_OrderedHashSet(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        key_heap_number: TNode<HeapNumber>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        entry_found: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) {
        let hash = Self::CallGetHashRaw(this, TNode::<HeapObject>::new_T::<HeapNumber>(key_heap_number));
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            result,
            CodeAssembler::Signed(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(hash),
                )),
            ),
        );
        let key_float = CodeStubAssembler::LoadHeapNumberValue(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<HeapNumber>(key_heap_number),
        );
        {
            rt::temp!(t_1, __Cr_function_fn_490df);
            __Cr_function_fn_490df::__Cr_ctor_Lambda_void_Lambda_647_a06d8(
                t_1.p(),
                CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForHeapNumberKey_Lambda::<OrderedHashSet> {
                    this_: this,
                    key_float: &raw const key_float,
                    _of: std::marker::PhantomData,
                },
            );
            Self::FindOrderedHashTableEntry::<
                OrderedHashSet,
                1,
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashSet::kPrefixSize },
            >(this, table, hash, t_1.live(), result, entry_found, not_found);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForHeapNumberKey_Lambda<CollectionType> {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key_float: *const TNode<Float64T>,
    pub _of: std::marker::PhantomData<CollectionType>,
}

impl<CollectionType: Copy>
    CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForHeapNumberKey_Lambda<CollectionType>
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        other_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        CollectionsBuiltinsAssembler::SameValueZeroHeapNumber(
            (*this).this_,
            *(*this).key_float,
            other_key,
            if_same,
            if_not_same,
        );
    }
}

impl CollectionsBuiltinsAssembler {
    pub unsafe fn FindOrderedHashTableEntryForBigIntKey_OrderedHashMap(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        mut key_big_int: TNode<BigInt>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        entry_found: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) {
        let hash = Self::CallGetHashRaw(this, TNode::<HeapObject>::new_T::<BigInt>(key_big_int));
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            result,
            CodeAssembler::Signed(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(hash),
                )),
            ),
        );
        {
            rt::temp!(t_1, __Cr_function_fn_490df);
            __Cr_function_fn_490df::__Cr_ctor_Lambda_void_Lambda_647_91859(
                t_1.p(),
                CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForBigIntKey_Lambda::<OrderedHashMap> {
                    this_: this,
                    key_big_int: &raw mut key_big_int,
                    _of: std::marker::PhantomData,
                },
            );
            Self::FindOrderedHashTableEntry::<
                OrderedHashMap,
                2,
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashMap::kPrefixSize },
            >(this, table, hash, t_1.live(), result, entry_found, not_found);
        }
    }

    pub unsafe fn FindOrderedHashTableEntryForBigIntKey_OrderedHashSet(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        mut key_big_int: TNode<BigInt>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        entry_found: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) {
        let hash = Self::CallGetHashRaw(this, TNode::<HeapObject>::new_T::<BigInt>(key_big_int));
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            result,
            CodeAssembler::Signed(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(hash),
                )),
            ),
        );
        {
            rt::temp!(t_1, __Cr_function_fn_490df);
            __Cr_function_fn_490df::__Cr_ctor_Lambda_void_Lambda_647_909f5(
                t_1.p(),
                CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForBigIntKey_Lambda::<OrderedHashSet> {
                    this_: this,
                    key_big_int: &raw mut key_big_int,
                    _of: std::marker::PhantomData,
                },
            );
            Self::FindOrderedHashTableEntry::<
                OrderedHashSet,
                1,
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashSet::kPrefixSize },
            >(this, table, hash, t_1.live(), result, entry_found, not_found);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForBigIntKey_Lambda<CollectionType> {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key_big_int: *mut TNode<BigInt>,
    pub _of: std::marker::PhantomData<CollectionType>,
}

impl<CollectionType: Copy> CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForBigIntKey_Lambda<CollectionType> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        other_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        CollectionsBuiltinsAssembler::SameValueZeroBigInt(
            (*this).this_,
            *(*this).key_big_int,
            other_key,
            if_same,
            if_not_same,
        );
    }
}

impl CollectionsBuiltinsAssembler {
    /// Specialization for non-strings, non-numbers. For those we only need
    /// reference equality to compare the keys.
    /// The {result} variable will contain the entry index if the key was found,
    /// or the hash code otherwise. If the hash-code has not been computed, it
    /// should be Smi -1.
    pub unsafe fn FindOrderedHashTableEntryForOtherKey_OrderedHashMap(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        mut key_heap_object: TNode<HeapObject>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        entry_found: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) {
        let hash = Self::GetHash(this, key_heap_object);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            result,
            CodeAssembler::Signed(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(hash),
                )),
            ),
        );
        {
            rt::temp!(t_1, __Cr_function_fn_490df);
            __Cr_function_fn_490df::__Cr_ctor_Lambda_void_Lambda_647_90b58(
                t_1.p(),
                CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForOtherKey_Lambda::<OrderedHashMap> {
                    this_: this,
                    key_heap_object: &raw mut key_heap_object,
                    _of: std::marker::PhantomData,
                },
            );
            Self::FindOrderedHashTableEntry::<
                OrderedHashMap,
                2,
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashMap::kPrefixSize },
            >(this, table, hash, t_1.live(), result, entry_found, not_found);
        }
    }

    pub unsafe fn FindOrderedHashTableEntryForOtherKey_OrderedHashSet(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        mut key_heap_object: TNode<HeapObject>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        entry_found: *mut CodeAssemblerLabel,
        not_found: *mut CodeAssemblerLabel,
    ) {
        let hash = Self::GetHash(this, key_heap_object);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            result,
            CodeAssembler::Signed(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(hash),
                )),
            ),
        );
        {
            rt::temp!(t_1, __Cr_function_fn_490df);
            __Cr_function_fn_490df::__Cr_ctor_Lambda_void_Lambda_647_54273(
                t_1.p(),
                CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForOtherKey_Lambda::<OrderedHashSet> {
                    this_: this,
                    key_heap_object: &raw mut key_heap_object,
                    _of: std::marker::PhantomData,
                },
            );
            Self::FindOrderedHashTableEntry::<
                OrderedHashSet,
                1,
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashSet::kPrefixSize },
            >(this, table, hash, t_1.live(), result, entry_found, not_found);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForOtherKey_Lambda<CollectionType> {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key_heap_object: *mut TNode<HeapObject>,
    pub _of: std::marker::PhantomData<CollectionType>,
}

impl CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForOtherKey_Lambda<OrderedHashMap> {
    #[inline]
    pub unsafe fn internal_call_TNode_Object_CodeAssemblerLabel_ptr_CodeAssembl_0cdbc(
        this: *const Self,
        other_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*(*this).this_).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(*(*this).key_heap_object),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(other_key),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bb2d8.p() }),
            )),
            if_same,
            if_not_same,
            branch_hint::kNone,
        );
    }
}

impl CollectionsBuiltinsAssembler_FindOrderedHashTableEntryForOtherKey_Lambda<OrderedHashSet> {
    #[inline]
    pub unsafe fn internal_call_TNode_Object_CodeAssemblerLabel_ptr_CodeAssembl_a10a6(
        this: *const Self,
        other_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*(*this).this_).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<HeapObject>(*(*this).key_heap_object),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(other_key),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8e26e.p() }),
            )),
            if_same,
            if_not_same,
            branch_hint::kNone,
        );
    }
}

impl CollectionsBuiltinsAssembler {
    /// Specialization for bigints.
    /// The {result} variable will contain the entry index if the key was found,
    /// or the hash code otherwise.
    pub unsafe fn SameValueZeroBigInt(
        this: *mut Self,
        key: TNode<BigInt>,
        candidate_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<Object>(candidate_key),
            )),
            if_not_same,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsBigInt(
                &raw mut (*this).base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    candidate_key,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            if_not_same,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(
                    CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_TNode_Object_1410::<BigInt, Object>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        Runtime::kBigIntEqualToBigInt,
                        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(&raw mut (*this).base.base)),
                        key,
                        candidate_key,
                    ),
                ),
                TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(
                    &raw mut (*this).base.base,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fed44.p() }),
            )),
            if_same,
            if_not_same,
            branch_hint::kNone,
        );
    }

    /// Specialization for heap numbers.
    /// The {result} variable will contain the entry index if the key was found,
    /// or the hash code otherwise.
    pub unsafe fn SameValueZeroHeapNumber(
        this: *mut Self,
        key_float: TNode<Float64T>,
        candidate_key: TNode<Object>,
        if_same: *mut CodeAssemblerLabel,
        if_not_same: *mut CodeAssemblerLabel,
    ) {
        rt::local!(if_smi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_smi,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_smi = rt::guard(if_smi);
        rt::local!(if_keyisnan, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_keyisnan,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_keyisnan = rt::guard(if_keyisnan);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<Object>(candidate_key),
            )),
            if_smi,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    candidate_key,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            if_not_same,
            goto_hint::kNone,
        );
        // {candidate_key} is a heap number.
        let candidate_float = CodeStubAssembler::LoadHeapNumberValue(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                candidate_key,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Float64Equal(
                &raw mut (*this).base.base.base_CodeAssembler,
                key_float,
                candidate_float,
            )),
            if_same,
            goto_hint::kNone,
        );
        // SameValueZero needs to treat NaNs as equal. First check if {key_float}
        // is NaN.
        CodeStubAssembler::BranchIfFloat64IsNaN(&raw mut (*this).base.base, key_float, if_keyisnan, if_not_same);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_keyisnan);
        // Return true iff {candidate_key} is NaN.
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Float64Equal(
                &raw mut (*this).base.base.base_CodeAssembler,
                candidate_float,
                candidate_float,
            )),
            if_not_same,
            if_same,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_smi);
        let candidate_float = CodeStubAssembler::SmiToFloat64(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                candidate_key,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Float64Equal(
                &raw mut (*this).base.base.base_CodeAssembler,
                key_float,
                candidate_float,
            )),
            if_same,
            if_not_same,
            branch_hint::kNone,
        );
    }
}

impl Generate {
    pub unsafe fn OrderedHashTableHealIndex(state: *mut CodeAssemblerState) {
        rt::local!(assembler, OrderedHashTableHealIndexAssembler);
        OrderedHashTableHealIndexAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"OrderedHashTableHealIndex".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1321,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::OrderedHashTableHealIndex);
        OrderedHashTableHealIndexAssembler::GenerateOrderedHashTableHealIndexImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableHealIndexAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableHealIndexAssembler_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableHealIndexAssembler),
    pub delete: unsafe fn(*mut OrderedHashTableHealIndexAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut OrderedHashTableHealIndexAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut OrderedHashTableHealIndexAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable: unsafe fn(
        *mut OrderedHashTableHealIndexAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
    ) -> TNode<HeapObject>,
}

impl rt::Destroy for OrderedHashTableHealIndexAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut OrderedHashTableHealIndexAssembler) { OrderedHashTableHealIndexAssembler::dtor(this) }
}

pub static OrderedHashTableHealIndexAssembler_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableHealIndexAssembler_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableHealIndexAssembler_vtable {
        destroy: OrderedHashTableHealIndexAssembler::dtor,
        delete: |p0| unsafe {
            OrderedHashTableHealIndexAssembler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                p0 as *mut CollectionsBuiltinsAssembler,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
            CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                p0 as *mut CollectionsBuiltinsAssembler,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        AllocateTable: |p0, p1, p2| unsafe {
            CollectionsBuiltinsAssembler::AllocateTable(p0 as *mut CollectionsBuiltinsAssembler, p1, rt::same_bytes(p2))
        },
    },
},));

impl OrderedHashTableHealIndexAssembler {
    pub unsafe fn GenerateOrderedHashTableHealIndexImpl(this: *mut Self) {
        let table = Self::Parameter_HeapObject(
            this,
            OrderedHashTableHealIndexDescriptor::kTable,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_65cfc.p() }),
        );
        let index = Self::Parameter_Smi(
            this,
            OrderedHashTableHealIndexDescriptor::kIndex,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_534f8.p() }),
        );
        rt::local!(return_index, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_index,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_index = rt::guard(return_index);
        rt::local!(return_zero, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_zero,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_zero = rt::guard(return_zero);
        // Check if we need to update the {index}.
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiLessThan(
                &raw mut (*this).base.base.base,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base.base.base_CodeAssembler, 0),
                index,
            )),
            return_zero,
            goto_hint::kNone,
        );
        // Check if the {table} was cleared.
        let number_of_deleted_elements = CodeStubAssembler::LoadAndUntagToWord32ObjectField(
            &raw mut (*this).base.base.base,
            table,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElementsOffset::<{ OrderedHashMap::kPrefixSize }>(),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Equal_TNode_Word32T(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(number_of_deleted_elements),
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    kClearedTableSentinel,
                )),
            )),
            return_zero,
            goto_hint::kNone,
        );
        rt::local!(var_i, TypedCodeAssemblerVariable<Int32T>);
        TypedCodeAssemblerVariable::<Int32T>::ctor_T::<{ PhiMachineRepresentationOf }>(
            var_i,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base.base.base_CodeAssembler, 0),
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_i = rt::guard(var_i);
        rt::local!(var_index, TypedCodeAssemblerVariable<Smi>);
        TypedCodeAssemblerVariable::<Smi>::ctor_T::<{ PhiMachineRepresentationOf_Smi }>(
            var_index,
            index,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_index = rt::guard(var_index);
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            loop_,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_i as *mut CodeAssemblerVariable, var_index as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, loop_);
        let i = TypedCodeAssemblerVariable::<Int32T>::value(var_i);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32LessThan(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(i),
                TNode::<Word32T>::new_T::<Int32T>(number_of_deleted_elements),
            )),
            return_index,
            goto_hint::kNone,
        );
        let removed_index =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeStubAssembler::LoadFixedArrayElement_UintPtrT(
                    &raw mut (*this).base.base.base,
                    <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<
                        HeapObject,
                    >(
                        &raw mut (*this).base.base.base.base_CodeAssembler,
                        table,
                        rt::EMPTY.as_ptr(),
                    )),
                    CodeAssembler::ChangeUint32ToWord(
                        &raw mut (*this).base.base.base.base_CodeAssembler,
                        TNode::<Word32T>::new_T::<Int32T>(i),
                    ),
                    OrderedHashTable::<OrderedHashMap, 2>::RemovedHolesIndex::<{ OrderedHashMap::kPrefixSize }>()
                        .wrapping_mul(kTaggedSize),
                    check_bounds::kAlways,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiGreaterThanOrEqual(
                &raw mut (*this).base.base.base,
                removed_index,
                index,
            )),
            return_index,
            goto_hint::kNone,
        );
        CodeStubAssembler::Decrement_Smi(&raw mut (*this).base.base.base, var_index, 1);
        TypedCodeAssemblerVariable::<Int32T>::op_assign(
            var_i,
            CodeAssembler::Int32Add(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<Int32T>::value(var_i),
                CodeAssembler::Int32Constant(&raw mut (*this).base.base.base.base_CodeAssembler, 1),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, return_index);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(TypedCodeAssemblerVariable::<Smi>::value(var_index)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, return_zero);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                0,
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const OrderedHashTableHealIndexAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Parameter_HeapObject(
        this: *mut Self,
        index: OrderedHashTableHealIndexDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<HeapObject> {
        CodeAssembler::Parameter_HeapObject(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Smi(
        this: *mut Self,
        index: OrderedHashTableHealIndexDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Smi> {
        CodeAssembler::Parameter_Smi(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl CollectionsBuiltinsAssembler {
    pub unsafe fn Transition_OrderedHashMap(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        index: TNode<IntPtrT>,
        update_in_transition: *const __Cr_function_fn_38493,
    ) -> pair_2c20 {
        rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_index,
            index,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_index = rt::guard(var_index);
        rt::local!(var_table, TypedCodeAssemblerVariable<OrderedHashMap>);
        TypedCodeAssemblerVariable::<OrderedHashMap>::ctor_T::<{ PhiMachineRepresentationOf_OrderedHashMap }>(
            var_table,
            table,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_table = rt::guard(var_table);
        rt::local!(if_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_done = rt::guard(if_done);
        rt::local!(if_transition, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_transition,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_transition = rt::guard(if_transition);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<Object>(CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<OrderedHashMap>(TypedCodeAssemblerVariable::<OrderedHashMap>::value(
                        var_table,
                    )),
                    OrderedHashTable::<OrderedHashMap, 2>::NextTableOffset::<{ OrderedHashMap::kPrefixSize }>(),
                )),
            )),
            if_done,
            if_transition,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_transition);
        {
            rt::local!(loop_, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
                loop_,
                &raw mut (*this).base.base.base_CodeAssembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin_: &[var_table as *mut CodeAssemblerVariable, var_index as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 2,
                },
                CodeAssemblerLabel::kNonDeferred,
            );
            let _loop = rt::guard(loop_);
            rt::local!(done_loop, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                done_loop,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _done_loop = rt::guard(done_loop);
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, loop_);
            let current_table = TypedCodeAssemblerVariable::<OrderedHashMap>::value(var_table);
            let current_index = TypedCodeAssemblerVariable::<IntPtrT>::value(var_index);
            let next_table = CodeStubAssembler::LoadObjectField(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::new_T::<OrderedHashMap>(current_table),
                OrderedHashTable::<OrderedHashMap, 2>::NextTableOffset::<{ OrderedHashMap::kPrefixSize }>(),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode::<MaybeObject>::new_T::<Object>(next_table),
                )),
                done_loop,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<OrderedHashMap>::op_assign(
                var_table,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_OrderedHashMap(
                    &mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        next_table,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_index,
                CodeStubAssembler::SmiUntag(
                    &raw mut (*this).base.base,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<OrderedHashMap, Smi, Object>(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            builtin::OrderedHashTableHealIndex,
                            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(
                                &raw mut (*this).base.base,
                            )),
                            current_table,
                            CodeStubAssembler::SmiTag(&raw mut (*this).base.base, current_index),
                        ),
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, done_loop);
            // Update with the new {table} and {index}.
            __Cr_function_fn_38493::__Cr_call_T_T_const_ad0fb(
                update_in_transition,
                TypedCodeAssemblerVariable::<OrderedHashMap>::value(var_table),
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, if_done);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_done);
        pair_2c20::__Cr_new_T_T_155_a811d(
            TypedCodeAssemblerVariable::<OrderedHashMap>::value(var_table),
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
        )
    }

    pub unsafe fn Transition_OrderedHashSet(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        index: TNode<IntPtrT>,
        update_in_transition: *const __Cr_function_fn_96454,
    ) -> pair_a0c8 {
        rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_index,
            index,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_index = rt::guard(var_index);
        rt::local!(var_table, TypedCodeAssemblerVariable<OrderedHashSet>);
        TypedCodeAssemblerVariable::<OrderedHashSet>::ctor_T::<{ PhiMachineRepresentationOf_OrderedHashSet }>(
            var_table,
            table,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_table = rt::guard(var_table);
        rt::local!(if_done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_done,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_done = rt::guard(if_done);
        rt::local!(if_transition, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_transition,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_transition = rt::guard(if_transition);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<Object>(CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<OrderedHashSet>(TypedCodeAssemblerVariable::<OrderedHashSet>::value(
                        var_table,
                    )),
                    OrderedHashTable::<OrderedHashSet, 1>::NextTableOffset::<{ OrderedHashSet::kPrefixSize }>(),
                )),
            )),
            if_done,
            if_transition,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_transition);
        {
            rt::local!(loop_, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
                loop_,
                &raw mut (*this).base.base.base_CodeAssembler,
                initializer_list::<*mut CodeAssemblerVariable> {
                    __begin_: &[var_table as *mut CodeAssemblerVariable, var_index as *mut CodeAssemblerVariable]
                        as *const [*mut CodeAssemblerVariable; 2]
                        as *const *mut CodeAssemblerVariable,
                    __size_: 2,
                },
                CodeAssemblerLabel::kNonDeferred,
            );
            let _loop = rt::guard(loop_);
            rt::local!(done_loop, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                done_loop,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _done_loop = rt::guard(done_loop);
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, loop_);
            let current_table = TypedCodeAssemblerVariable::<OrderedHashSet>::value(var_table);
            let current_index = TypedCodeAssemblerVariable::<IntPtrT>::value(var_index);
            let next_table = CodeStubAssembler::LoadObjectField(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::new_T::<OrderedHashSet>(current_table),
                OrderedHashTable::<OrderedHashSet, 1>::NextTableOffset::<{ OrderedHashSet::kPrefixSize }>(),
            );
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                    &raw mut (*this).base.base,
                    TNode::<MaybeObject>::new_T::<Object>(next_table),
                )),
                done_loop,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<OrderedHashSet>::op_assign(
                var_table,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_OrderedHashSet(
                    &mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        next_table,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
                var_index,
                CodeStubAssembler::SmiUntag(
                    &raw mut (*this).base.base,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<OrderedHashSet, Smi, Object>(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            builtin::OrderedHashTableHealIndex,
                            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(
                                &raw mut (*this).base.base,
                            )),
                            current_table,
                            CodeStubAssembler::SmiTag(&raw mut (*this).base.base, current_index),
                        ),
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, done_loop);
            // Update with the new {table} and {index}.
            __Cr_function_fn_96454::__Cr_call_T_T_const_ad0fb(
                update_in_transition,
                TypedCodeAssemblerVariable::<OrderedHashSet>::value(var_table),
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, if_done);
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_done);
        pair_a0c8::__Cr_new_T_T_155_a811d(
            TypedCodeAssemblerVariable::<OrderedHashSet>::value(var_table),
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
        )
    }

    pub unsafe fn TransitionAndUpdate_JSMapIterator_OrderedHashMap(
        this: *mut Self,
        iterator: TNode<JSMapIterator>,
    ) -> pair_2c20 {
        rt::temp!(t_1, __Cr_function_fn_38493);
        Self::Transition_OrderedHashMap(
            this,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_OrderedHashMap(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<JSMapIterator>(iterator),
                    offset_of!(JSMapIterator, base.base.table_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
            CodeStubAssembler::LoadAndUntagPositiveSmiObjectField(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::new_T::<JSMapIterator>(iterator),
                offset_of!(JSMapIterator, base.base.index_) as i32,
            ),
            {
                __Cr_function_fn_38493::__Cr_ctor_Lambda_void_Lambda_647_6550e(
                    t_1.p(),
                    CollectionsBuiltinsAssembler_TransitionAndUpdate_Lambda::<JSMapIterator, OrderedHashMap> {
                        this_: this,
                        iterator,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            },
        )
    }

    pub unsafe fn TransitionAndUpdate_JSSetIterator_OrderedHashSet(
        this: *mut Self,
        iterator: TNode<JSSetIterator>,
    ) -> pair_a0c8 {
        rt::temp!(t_1, __Cr_function_fn_96454);
        Self::Transition_OrderedHashSet(
            this,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_OrderedHashSet(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<JSSetIterator>(iterator),
                    offset_of!(JSSetIterator, base.base.table_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
            CodeStubAssembler::LoadAndUntagPositiveSmiObjectField(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::new_T::<JSSetIterator>(iterator),
                offset_of!(JSSetIterator, base.base.index_) as i32,
            ),
            {
                __Cr_function_fn_96454::__Cr_ctor_Lambda_void_Lambda_647_c44f9(
                    t_1.p(),
                    CollectionsBuiltinsAssembler_TransitionAndUpdate_Lambda::<JSSetIterator, OrderedHashSet> {
                        this_: this,
                        iterator,
                        _of: std::marker::PhantomData,
                    },
                );
                t_1.live()
            },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_TransitionAndUpdate_Lambda<IteratorType, TableType> {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub iterator: TNode<IteratorType>,
    pub _of: std::marker::PhantomData<(IteratorType, TableType)>,
}

impl CollectionsBuiltinsAssembler_TransitionAndUpdate_Lambda<JSMapIterator, OrderedHashMap> {
    #[inline]
    pub unsafe fn call(this: *const Self, table: TNode<OrderedHashMap>, index: TNode<IntPtrT>) {
        // Update the {iterator} with the new state.
        CodeStubAssembler::StoreObjectField_TNode_Object(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::new_T::<JSMapIterator>((*this).iterator),
            offset_of!(JSMapIterator, base.base.table_) as i32,
            TNode::<Object>::new_T::<OrderedHashMap>(table),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::new_T::<JSMapIterator>((*this).iterator),
            offset_of!(JSMapIterator, base.base.index_) as i32,
            CodeStubAssembler::SmiTag(&raw mut (*(*this).this_).base.base, index),
        );
    }
}

impl CollectionsBuiltinsAssembler_TransitionAndUpdate_Lambda<JSSetIterator, OrderedHashSet> {
    #[inline]
    pub unsafe fn call_TNode_OrderedHashSet(this: *const Self, table: TNode<OrderedHashSet>, index: TNode<IntPtrT>) {
        // Update the {iterator} with the new state.
        CodeStubAssembler::StoreObjectField_TNode_Object(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::new_T::<JSSetIterator>((*this).iterator),
            offset_of!(JSSetIterator, base.base.table_) as i32,
            TNode::<Object>::new_T::<OrderedHashSet>(table),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::new_T::<JSSetIterator>((*this).iterator),
            offset_of!(JSSetIterator, base.base.index_) as i32,
            CodeStubAssembler::SmiTag(&raw mut (*(*this).this_).base.base, index),
        );
    }
}

impl CollectionsBuiltinsAssembler {
    pub unsafe fn TransitionOrderedHashSetNoUpdate(
        this: *mut Self,
        table_arg: TNode<OrderedHashSet>,
        index_arg: TNode<IntPtrT>,
    ) -> TorqueStructOrderedHashSetIndexPair {
        let mut table = TNode::<OrderedHashSet>::new();
        let mut index = TNode::<IntPtrT>::new();
        {
            rt::temp!(t_1, __Cr_function_fn_96454);
            __Cr_function_fn_96454::__Cr_ctor_Lambda_void_Lambda_647_f07ea(
                t_1.p(),
                CollectionsBuiltinsAssembler_TransitionOrderedHashSetNoUpdate_Lambda { _empty: 0 },
            );
            let mut t_3 = Self::Transition_OrderedHashSet(this, table_arg, index_arg, t_1.live());
            tuple_a65e::op_assign_77bd(&mut tie_48a3(&raw mut table, &raw mut index), &raw mut t_3);
        }
        TorqueStructOrderedHashSetIndexPair { table, index }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_TransitionOrderedHashSetNoUpdate_Lambda {
    pub _empty: u8,
}

impl CollectionsBuiltinsAssembler {
    pub unsafe fn NextSkipHashTableHoles_OrderedHashMap(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        index: TNode<IntPtrT>,
        if_end: *mut CodeAssemblerLabel,
    ) -> tuple_TNode_JSAny_92e7 {
        // Compute the used capacity for the {table}.
        let number_of_buckets = CodeStubAssembler::LoadAndUntagToWord32ObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<OrderedHashMap>(table),
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBucketsOffset::<{ OrderedHashMap::kPrefixSize }>(),
        );
        let number_of_elements = CodeStubAssembler::LoadAndUntagToWord32ObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<OrderedHashMap>(table),
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElementsOffset::<{ OrderedHashMap::kPrefixSize }>(),
        );
        let number_of_deleted_elements = CodeStubAssembler::LoadAndUntagToWord32ObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<OrderedHashMap>(table),
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElementsOffset::<{ OrderedHashMap::kPrefixSize }>(),
        );
        let used_capacity = CodeAssembler::Int32Add(
            &raw mut (*this).base.base.base_CodeAssembler,
            number_of_elements,
            number_of_deleted_elements,
        );
        Self::NextSkipHashTableHoles_OrderedHashMap_TNode_Int32T(
            this,
            table,
            number_of_buckets,
            used_capacity,
            index,
            if_end,
        )
    }

    pub unsafe fn NextSkipHashTableHoles_OrderedHashSet(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        index: TNode<IntPtrT>,
        if_end: *mut CodeAssemblerLabel,
    ) -> tuple_TNode_JSAny_92e7 {
        // Compute the used capacity for the {table}.
        let number_of_buckets = CodeStubAssembler::LoadAndUntagToWord32ObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<OrderedHashSet>(table),
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBucketsOffset::<{ OrderedHashSet::kPrefixSize }>(),
        );
        let number_of_elements = CodeStubAssembler::LoadAndUntagToWord32ObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<OrderedHashSet>(table),
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElementsOffset::<{ OrderedHashSet::kPrefixSize }>(),
        );
        let number_of_deleted_elements = CodeStubAssembler::LoadAndUntagToWord32ObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<OrderedHashSet>(table),
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElementsOffset::<{ OrderedHashSet::kPrefixSize }>(),
        );
        let used_capacity = CodeAssembler::Int32Add(
            &raw mut (*this).base.base.base_CodeAssembler,
            number_of_elements,
            number_of_deleted_elements,
        );
        Self::NextSkipHashTableHoles_OrderedHashSet_TNode_Int32T(
            this,
            table,
            number_of_buckets,
            used_capacity,
            index,
            if_end,
        )
    }

    pub unsafe fn NextSkipHashTableHoles_OrderedHashMap_TNode_Int32T(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        number_of_buckets: TNode<Int32T>,
        used_capacity: TNode<Int32T>,
        index: TNode<IntPtrT>,
        if_end: *mut CodeAssemblerLabel,
    ) -> tuple_TNode_JSAny_92e7 {
        rt::local!(var_index, TypedCodeAssemblerVariable<Int32T>);
        TypedCodeAssemblerVariable::<Int32T>::ctor_T::<{ PhiMachineRepresentationOf }>(
            var_index,
            CodeStubAssembler::TruncateIntPtrToInt32(&raw mut (*this).base.base, index),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_index = rt::guard(var_index);
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            loop_,
            &raw mut (*this).base.base.base_CodeAssembler,
            var_index as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        rt::local!(done_loop, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            done_loop,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done_loop = rt::guard(done_loop);
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, loop_);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32LessThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var_index)),
                TNode::<Word32T>::new_T::<Int32T>(used_capacity),
            )),
            if_end,
            goto_hint::kNone,
        );
        let entry_start_position = CodeAssembler::Int32Add(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::Int32Mul(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<Int32T>::value(var_index),
                CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205,
                ),
            ),
            number_of_buckets,
        );
        let entry_key =
            Self::UnsafeLoadKeyFromOrderedHashTableEntry::<OrderedHashMap, 2, { OrderedHashMap::kPrefixSize }>(
                this,
                table,
                CodeStubAssembler::ChangePositiveInt32ToIntPtr(&raw mut (*this).base.base, entry_start_position),
            );
        TypedCodeAssemblerVariable::<Int32T>::op_assign(
            var_index,
            CodeAssembler::Int32Add(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<Int32T>::value(var_index),
                CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, 1),
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsHashTableHole(
                &raw mut (*this).base.base,
                TNode::<Object>::new_T::<JSAny>(entry_key),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8e6ce.p() }),
            )),
            loop_,
            done_loop,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, done_loop);
        let a_2 = CodeStubAssembler::ChangePositiveInt32ToIntPtr(&raw mut (*this).base.base, entry_start_position);
        let a_3 = CodeStubAssembler::ChangePositiveInt32ToIntPtr(
            &raw mut (*this).base.base,
            TypedCodeAssemblerVariable::<Int32T>::value(var_index),
        );
        tuple_TNode_JSAny_92e7::new_TNode_JSAny_ref_f92a(entry_key, a_2, a_3)
    }

    pub unsafe fn NextSkipHashTableHoles_OrderedHashSet_TNode_Int32T(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        number_of_buckets: TNode<Int32T>,
        used_capacity: TNode<Int32T>,
        index: TNode<IntPtrT>,
        if_end: *mut CodeAssemblerLabel,
    ) -> tuple_TNode_JSAny_92e7 {
        rt::local!(var_index, TypedCodeAssemblerVariable<Int32T>);
        TypedCodeAssemblerVariable::<Int32T>::ctor_T::<{ PhiMachineRepresentationOf }>(
            var_index,
            CodeStubAssembler::TruncateIntPtrToInt32(&raw mut (*this).base.base, index),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_index = rt::guard(var_index);
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            loop_,
            &raw mut (*this).base.base.base_CodeAssembler,
            var_index as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        rt::local!(done_loop, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            done_loop,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done_loop = rt::guard(done_loop);
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, loop_);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Int32LessThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(TypedCodeAssemblerVariable::<Int32T>::value(var_index)),
                TNode::<Word32T>::new_T::<Int32T>(used_capacity),
            )),
            if_end,
            goto_hint::kNone,
        );
        let entry_start_position = CodeAssembler::Int32Add(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::Int32Mul(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<Int32T>::value(var_index),
                CodeAssembler::Int32Constant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9,
                ),
            ),
            number_of_buckets,
        );
        let entry_key =
            Self::UnsafeLoadKeyFromOrderedHashTableEntry::<OrderedHashSet, 1, { OrderedHashSet::kPrefixSize }>(
                this,
                table,
                CodeStubAssembler::ChangePositiveInt32ToIntPtr(&raw mut (*this).base.base, entry_start_position),
            );
        TypedCodeAssemblerVariable::<Int32T>::op_assign(
            var_index,
            CodeAssembler::Int32Add(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<Int32T>::value(var_index),
                CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, 1),
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsHashTableHole(
                &raw mut (*this).base.base,
                TNode::<Object>::new_T::<JSAny>(entry_key),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6e6ad.p() }),
            )),
            loop_,
            done_loop,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, done_loop);
        let a_2 = CodeStubAssembler::ChangePositiveInt32ToIntPtr(&raw mut (*this).base.base, entry_start_position);
        let a_3 = CodeStubAssembler::ChangePositiveInt32ToIntPtr(
            &raw mut (*this).base.base,
            TypedCodeAssemblerVariable::<Int32T>::value(var_index),
        );
        tuple_TNode_JSAny_92e7::new_TNode_JSAny_ref_f92a(entry_key, a_2, a_3)
    }

    /// Direct iteration helpers.
    pub unsafe fn NextKeyIndexPairUnmodifiedTable_OrderedHashMap(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        number_of_buckets: TNode<Int32T>,
        used_capacity: TNode<Int32T>,
        index: TNode<IntPtrT>,
        if_end: *mut CodeAssemblerLabel,
    ) -> TorqueStructKeyIndexPair {
        // Unmodified tables do not have transitions.
        let mut key = TNode::<JSAny>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut next_index = TNode::<IntPtrT>::new();
        let mut t_2 = Self::NextSkipHashTableHoles_OrderedHashMap_TNode_Int32T(
            this,
            table,
            number_of_buckets,
            used_capacity,
            index,
            if_end,
        );
        tuple_TNode_JSAny_ref_9775::op_assign_TNode_JSAny_9a46(
            &mut tie_TNode_JSAny_45f4(&raw mut key, &raw mut entry_start_position, &raw mut next_index),
            &raw mut t_2,
        );
        TorqueStructKeyIndexPair { key, index: next_index }
    }

    pub unsafe fn NextKeyIndexPairUnmodifiedTable_OrderedHashSet(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        number_of_buckets: TNode<Int32T>,
        used_capacity: TNode<Int32T>,
        index: TNode<IntPtrT>,
        if_end: *mut CodeAssemblerLabel,
    ) -> TorqueStructKeyIndexPair {
        // Unmodified tables do not have transitions.
        let mut key = TNode::<JSAny>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut next_index = TNode::<IntPtrT>::new();
        let mut t_2 = Self::NextSkipHashTableHoles_OrderedHashSet_TNode_Int32T(
            this,
            table,
            number_of_buckets,
            used_capacity,
            index,
            if_end,
        );
        tuple_TNode_JSAny_ref_9775::op_assign_TNode_JSAny_9a46(
            &mut tie_TNode_JSAny_45f4(&raw mut key, &raw mut entry_start_position, &raw mut next_index),
            &raw mut t_2,
        );
        TorqueStructKeyIndexPair { key, index: next_index }
    }

    pub unsafe fn NextKeyIndexPair_OrderedHashMap(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        index: TNode<IntPtrT>,
        if_end: *mut CodeAssemblerLabel,
    ) -> TorqueStructKeyIndexPair {
        let mut key = TNode::<JSAny>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut next_index = TNode::<IntPtrT>::new();
        let mut t_2 = Self::NextSkipHashTableHoles_OrderedHashMap(this, table, index, if_end);
        tuple_TNode_JSAny_ref_9775::op_assign_TNode_JSAny_9a46(
            &mut tie_TNode_JSAny_45f4(&raw mut key, &raw mut entry_start_position, &raw mut next_index),
            &raw mut t_2,
        );
        TorqueStructKeyIndexPair { key, index: next_index }
    }

    pub unsafe fn NextKeyIndexPair_OrderedHashSet(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        index: TNode<IntPtrT>,
        if_end: *mut CodeAssemblerLabel,
    ) -> TorqueStructKeyIndexPair {
        let mut key = TNode::<JSAny>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut next_index = TNode::<IntPtrT>::new();
        let mut t_2 = Self::NextSkipHashTableHoles_OrderedHashSet(this, table, index, if_end);
        tuple_TNode_JSAny_ref_9775::op_assign_TNode_JSAny_9a46(
            &mut tie_TNode_JSAny_45f4(&raw mut key, &raw mut entry_start_position, &raw mut next_index),
            &raw mut t_2,
        );
        TorqueStructKeyIndexPair { key, index: next_index }
    }

    pub unsafe fn NextKeyValueIndexTupleUnmodifiedTable(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        number_of_buckets: TNode<Int32T>,
        used_capacity: TNode<Int32T>,
        index: TNode<IntPtrT>,
        if_end: *mut CodeAssemblerLabel,
    ) -> TorqueStructKeyValueIndexTuple {
        let mut key = TNode::<JSAny>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut next_index = TNode::<IntPtrT>::new();
        let mut t_2 = Self::NextSkipHashTableHoles_OrderedHashMap_TNode_Int32T(
            this,
            table,
            number_of_buckets,
            used_capacity,
            index,
            if_end,
        );
        tuple_TNode_JSAny_ref_9775::op_assign_TNode_JSAny_9a46(
            &mut tie_TNode_JSAny_45f4(&raw mut key, &raw mut entry_start_position, &raw mut next_index),
            &raw mut t_2,
        );
        let value =
            <CodeAssembler_CheckedNode<Union_Smi_HeapNumber_bc61, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<
                Union_Smi_HeapNumber_bc61,
            >(
                &raw mut (*this).base.base.base_CodeAssembler,
                Self::UnsafeLoadValueFromOrderedHashMapEntry(this, table, entry_start_position),
                rt::EMPTY.as_ptr(),
            ));
        TorqueStructKeyValueIndexTuple { key, value, index: next_index }
    }

    pub unsafe fn NextKeyValueIndexTuple(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        index: TNode<IntPtrT>,
        if_end: *mut CodeAssemblerLabel,
    ) -> TorqueStructKeyValueIndexTuple {
        let mut key = TNode::<JSAny>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut next_index = TNode::<IntPtrT>::new();
        let mut t_2 = Self::NextSkipHashTableHoles_OrderedHashMap(this, table, index, if_end);
        tuple_TNode_JSAny_ref_9775::op_assign_TNode_JSAny_9a46(
            &mut tie_TNode_JSAny_45f4(&raw mut key, &raw mut entry_start_position, &raw mut next_index),
            &raw mut t_2,
        );
        let value =
            <CodeAssembler_CheckedNode<Union_Smi_HeapNumber_bc61, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<
                Union_Smi_HeapNumber_bc61,
            >(
                &raw mut (*this).base.base.base_CodeAssembler,
                Self::UnsafeLoadValueFromOrderedHashMapEntry(this, table, entry_start_position),
                rt::EMPTY.as_ptr(),
            ));
        TorqueStructKeyValueIndexTuple { key, value, index: next_index }
    }

    pub unsafe fn LoadTable(this: *mut Self, receiver: TNode<JSMap>) -> TNode<OrderedHashMap> {
        CodeStubAssembler::LoadObjectField_OrderedHashMap(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<JSMap>(receiver),
            offset_of!(JSMap, base.table_) as i32,
        )
    }

    pub unsafe fn TableGetIfExists(
        this: *mut Self,
        context: TNode<Context>,
        receiver: TNode<JSMap>,
        table: TNode<OrderedHashMap>,
        key: TNode<Object>,
        if_found: *mut CodeAssemblerLabel,
        if_not_found: *mut CodeAssemblerLabel,
    ) -> TNode<JSAny> {
        let index = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<OrderedHashMap, Object, Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::FindOrderedHashMapEntry,
                TNode::<Object>::new_T::<Context>(context),
                table,
                key,
            ),
            rt::EMPTY.as_ptr(),
        ));
        rt::local!(if_found_internal, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_found_internal,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_found_internal = rt::guard(if_found_internal);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiGreaterThanOrEqual(
                &raw mut (*this).base.base,
                index,
                CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            )),
            if_found_internal,
            if_not_found,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_found_internal);
        let res =
            <CodeAssembler_CheckedNode<Union_Smi_HeapNumber_bc61, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<
                Union_Smi_HeapNumber_bc61,
            >(
                &raw mut (*this).base.base.base_CodeAssembler,
                Self::LoadValueFromOrderedHashMapEntry(
                    this,
                    table,
                    CodeStubAssembler::SmiUntag(&raw mut (*this).base.base, index),
                    check_bounds::kAlways,
                ),
                rt::EMPTY.as_ptr(),
            ));
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, if_found);
        res
    }
}

impl Generate {
    pub unsafe fn MapPrototypeGet(state: *mut CodeAssemblerState) {
        rt::local!(assembler, MapPrototypeGetAssembler);
        MapPrototypeGetAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MapPrototypeGet".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1608,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeGet);
        MapPrototypeGetAssembler::GenerateMapPrototypeGetImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetAssembler_vtable {
    pub destroy: unsafe fn(*mut MapPrototypeGetAssembler),
    pub delete: unsafe fn(*mut MapPrototypeGetAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut MapPrototypeGetAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut MapPrototypeGetAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut MapPrototypeGetAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for MapPrototypeGetAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeGetAssembler) { MapPrototypeGetAssembler::dtor(this) }
}

pub static MapPrototypeGetAssembler_VTABLE: rt::Const<(rt::VTable<MapPrototypeGetAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeGetAssembler_vtable {
            destroy: MapPrototypeGetAssembler::dtor,
            delete: |p0| unsafe {
                MapPrototypeGetAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl MapPrototypeGetAssembler {
    pub unsafe fn GenerateMapPrototypeGetImpl(this: *mut Self) {
        let orig_receiver = Self::Parameter_JSAny(
            this,
            Builtin_MapPrototypeGet_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_87ceb.p() }),
        );
        let key = Self::Parameter_JSAny(
            this,
            Builtin_MapPrototypeGet_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1ff37.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_MapPrototypeGet_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d9ff1.p() }),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(orig_receiver),
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.get".as_ptr(),
        );
        let receiver =
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSMap_JSMap(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ));
        rt::local!(if_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_found = rt::guard(if_found);
        rt::local!(if_not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_not_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_found = rt::guard(if_not_found);
        let res = TNode::<Object>::new_T::<JSAny>(CollectionsBuiltinsAssembler::TableGetIfExists(
            this as *mut CollectionsBuiltinsAssembler,
            context,
            receiver,
            CollectionsBuiltinsAssembler::LoadTable(this as *mut CollectionsBuiltinsAssembler, receiver),
            TNode::<Object>::new_T::<JSAny>(key),
            if_found,
            if_not_found,
        ));
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_found);
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base.base_CodeAssembler, res);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_not_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MapPrototypeGetAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_MapPrototypeGet_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_MapPrototypeGet_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn MapPrototypeHas(state: *mut CodeAssemblerState) {
        rt::local!(assembler, MapPrototypeHasAssembler);
        MapPrototypeHasAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MapPrototypeHas".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1628,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeHas);
        MapPrototypeHasAssembler::GenerateMapPrototypeHasImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeHasAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeHasAssembler_vtable {
    pub destroy: unsafe fn(*mut MapPrototypeHasAssembler),
    pub delete: unsafe fn(*mut MapPrototypeHasAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut MapPrototypeHasAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut MapPrototypeHasAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut MapPrototypeHasAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for MapPrototypeHasAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeHasAssembler) { MapPrototypeHasAssembler::dtor(this) }
}

pub static MapPrototypeHasAssembler_VTABLE: rt::Const<(rt::VTable<MapPrototypeHasAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeHasAssembler_vtable {
            destroy: MapPrototypeHasAssembler::dtor,
            delete: |p0| unsafe {
                MapPrototypeHasAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl MapPrototypeHasAssembler {
    pub unsafe fn GenerateMapPrototypeHasImpl(this: *mut Self) {
        let orig_receiver = Self::Parameter_JSAny(
            this,
            Builtin_MapPrototypeHas_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1b9e6.p() }),
        );
        let key = Self::Parameter_JSAny(
            this,
            Builtin_MapPrototypeHas_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5e55a.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_MapPrototypeHas_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8d42d.p() }),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(orig_receiver),
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.has".as_ptr(),
        );
        let receiver =
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSMap_JSMap(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ));
        let table = CollectionsBuiltinsAssembler::LoadTable(this as *mut CollectionsBuiltinsAssembler, receiver);
        rt::local!(if_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_found = rt::guard(if_found);
        rt::local!(if_not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_not_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_found = rt::guard(if_not_found);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CollectionsBuiltinsAssembler::TableHasKey(
                this as *mut CollectionsBuiltinsAssembler,
                TNode::<Object>::new_T::<Context>(context),
                table,
                key,
            )),
            if_found,
            if_not_found,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_not_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(
                &raw mut (*this).base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MapPrototypeHasAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_MapPrototypeHas_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_MapPrototypeHas_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl CollectionsBuiltinsAssembler {
    pub unsafe fn TableHasKey(
        this: *mut Self,
        context: TNode<Object>,
        table: TNode<OrderedHashMap>,
        key: TNode<JSAny>,
    ) -> TNode<BoolT> {
        let index = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<OrderedHashMap, JSAny, Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::FindOrderedHashMapEntry,
                context,
                table,
                key,
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeStubAssembler::SmiGreaterThanOrEqual(
            &raw mut (*this).base.base,
            index,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
        )
    }

    /// Normalizes -0 to +0.
    pub unsafe fn NormalizeNumberKey(this: *mut Self, key: TNode<JSAny>) -> TNode<JSAny> {
        rt::local!(result, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor_T::<{ PhiMachineRepresentationOf_JSAny }>(
            result,
            key,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _result = rt::guard(result);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<JSAny>(key),
            )),
            done,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(TorqueGeneratedExportedMacrosAssembler::IsHeapNumber(
                &raw mut (*this).base.base.base_TorqueGeneratedExportedMacrosAssembler,
                <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    key,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            done,
            goto_hint::kNone,
        );
        let number = CodeStubAssembler::LoadHeapNumberValue(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                key,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Float64Equal(
                &raw mut (*this).base.base.base_CodeAssembler,
                number,
                CodeAssembler::Float64Constant(&raw mut (*this).base.base.base_CodeAssembler, 0.0),
            )),
            done,
            goto_hint::kNone,
        );
        // We know the value is zero, so we take the key to be Smi 0.
        // Another option would be to normalize to Smi here.
        TypedCodeAssemblerVariable::<JSAny>::op_assign(
            result,
            TNode::<JSAny>::new_T::<Smi>(CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0)),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, done);
        TypedCodeAssemblerVariable::<JSAny>::value(result)
    }

    pub unsafe fn AddToOrderedHashTable_OrderedHashMap(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        key: *mut TypedCodeAssemblerVariable<JSAny>,
        grow: *const __Cr_function_7c2b3<TNode<OrderedHashMap>>,
        store_at_new_entry: *const __Cr_function_fn_38493,
        store_at_existing_entry: *const __Cr_function_fn_38493,
    ) -> TNode<OrderedHashMap> {
        rt::local!(table_var, TypedCodeAssemblerVariable<OrderedHashMap>);
        TypedCodeAssemblerVariable::<OrderedHashMap>::ctor_T::<{ PhiMachineRepresentationOf_OrderedHashMap }>(
            table_var,
            table,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _table_var = rt::guard(table_var);
        rt::local!(entry_start_position_or_hash, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            entry_start_position_or_hash,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _entry_start_position_or_hash = rt::guard(entry_start_position_or_hash);
        rt::local!(entry_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            entry_found,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _entry_found = rt::guard(entry_found);
        rt::local!(not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            not_found,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_found = rt::guard(not_found);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        Self::TryLookupOrderedHashTableIndex_OrderedHashMap(
            this,
            table,
            key,
            entry_start_position_or_hash,
            entry_found,
            not_found,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, entry_found);
        // If we found the entry, we just store the value there.
        __Cr_function_fn_38493::__Cr_call_T_T_const_ad0fb(
            store_at_existing_entry,
            table,
            TypedCodeAssemblerVariable::<IntPtrT>::value(entry_start_position_or_hash),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
        rt::local!(no_hash, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            no_hash,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _no_hash = rt::guard(no_hash);
        rt::local!(add_entry, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            add_entry,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _add_entry = rt::guard(add_entry);
        rt::local!(store_new_entry, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            store_new_entry,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _store_new_entry = rt::guard(store_new_entry);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, not_found);
        // If the key is a Smi, we know the hash has been computed.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value(key)),
            )),
            add_entry,
            goto_hint::kNone,
        );
        // If we have a hash code, we can start adding the new entry.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrGreaterThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(
                    entry_start_position_or_hash,
                )),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    0,
                )),
            )),
            add_entry,
            goto_hint::kNone,
        );
        // Otherwise, go to runtime to compute the hash code.
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            entry_start_position_or_hash,
            CodeStubAssembler::SmiUntag(
                &raw mut (*this).base.base,
                Self::CallGetOrCreateHashRaw(
                    this,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<JSAny>::value(key),
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, add_entry);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, add_entry);
        rt::local!(number_of_buckets, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            number_of_buckets,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _number_of_buckets = rt::guard(number_of_buckets);
        rt::local!(occupancy, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            occupancy,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _occupancy = rt::guard(occupancy);
        // Check we have enough space for the entry.
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            number_of_buckets,
            CodeStubAssembler::PositiveSmiUntag(
                &raw mut (*this).base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::UnsafeLoadFixedArrayElement(
                        &raw mut (*this).base.base,
                        TNode::<FixedArray>::new_T::<OrderedHashMap>(table),
                        OrderedHashTable::<OrderedHashMap, 2>::NumberOfBucketsIndex::<{ OrderedHashMap::kPrefixSize }>(
                        ),
                        0,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        let capacity = CodeAssembler::WordShl(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(number_of_buckets)),
            1,
        );
        let number_of_elements = CodeStubAssembler::LoadAndUntagPositiveSmiObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<OrderedHashMap>(table),
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElementsOffset::<{ OrderedHashMap::kPrefixSize }>(),
        );
        let number_of_deleted = CodeStubAssembler::PositiveSmiUntag(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<OrderedHashMap>(table),
                    OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElementsOffset::<
                        { OrderedHashMap::kPrefixSize },
                    >(),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            occupancy,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                number_of_elements,
                number_of_deleted,
            ),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(occupancy)),
                capacity,
            )),
            store_new_entry,
            goto_hint::kNone,
        );
        // We do not have enough space, grow the table and reload the relevant
        // fields.
        TypedCodeAssemblerVariable::<OrderedHashMap>::op_assign(
            table_var,
            __Cr_function_7c2b3::<TNode<OrderedHashMap>>::call(grow),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            number_of_buckets,
            CodeStubAssembler::PositiveSmiUntag(
                &raw mut (*this).base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::UnsafeLoadFixedArrayElement(
                        &raw mut (*this).base.base,
                        TNode::<FixedArray>::new_T::<OrderedHashMap>(
                            TypedCodeAssemblerVariable::<OrderedHashMap>::value(table_var),
                        ),
                        OrderedHashTable::<OrderedHashMap, 2>::NumberOfBucketsIndex::<{ OrderedHashMap::kPrefixSize }>(
                        ),
                        0,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        let new_number_of_elements = CodeStubAssembler::LoadAndUntagPositiveSmiObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<OrderedHashMap>(TypedCodeAssemblerVariable::<OrderedHashMap>::value(
                table_var,
            )),
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElementsOffset::<{ OrderedHashMap::kPrefixSize }>(),
        );
        let new_number_of_deleted = CodeStubAssembler::PositiveSmiUntag(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<OrderedHashMap>(TypedCodeAssemblerVariable::<OrderedHashMap>::value(
                        table_var,
                    )),
                    OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElementsOffset::<
                        { OrderedHashMap::kPrefixSize },
                    >(),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            occupancy,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                new_number_of_elements,
                new_number_of_deleted,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, store_new_entry);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, store_new_entry);
        Self::StoreOrderedHashTableNewEntry::<
            OrderedHashMap,
            2,
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
            { OrderedHashMap::kPrefixSize },
        >(
            this,
            TypedCodeAssemblerVariable::<OrderedHashMap>::value(table_var),
            TypedCodeAssemblerVariable::<IntPtrT>::value(entry_start_position_or_hash),
            TypedCodeAssemblerVariable::<IntPtrT>::value(number_of_buckets),
            TypedCodeAssemblerVariable::<IntPtrT>::value(occupancy),
            store_at_new_entry,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, done);
        TypedCodeAssemblerVariable::<OrderedHashMap>::value(table_var)
    }

    pub unsafe fn AddToOrderedHashTable_OrderedHashSet(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        key: *mut TypedCodeAssemblerVariable<JSAny>,
        grow: *const __Cr_function_7c2b3<TNode<OrderedHashSet>>,
        store_at_new_entry: *const __Cr_function_fn_96454,
        store_at_existing_entry: *const __Cr_function_fn_96454,
    ) -> TNode<OrderedHashSet> {
        rt::local!(table_var, TypedCodeAssemblerVariable<OrderedHashSet>);
        TypedCodeAssemblerVariable::<OrderedHashSet>::ctor_T::<{ PhiMachineRepresentationOf_OrderedHashSet }>(
            table_var,
            table,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _table_var = rt::guard(table_var);
        rt::local!(entry_start_position_or_hash, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            entry_start_position_or_hash,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _entry_start_position_or_hash = rt::guard(entry_start_position_or_hash);
        rt::local!(entry_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            entry_found,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _entry_found = rt::guard(entry_found);
        rt::local!(not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            not_found,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_found = rt::guard(not_found);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        Self::TryLookupOrderedHashTableIndex_OrderedHashSet(
            this,
            table,
            key,
            entry_start_position_or_hash,
            entry_found,
            not_found,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, entry_found);
        // If we found the entry, we just store the value there.
        __Cr_function_fn_96454::__Cr_call_T_T_const_ad0fb(
            store_at_existing_entry,
            table,
            TypedCodeAssemblerVariable::<IntPtrT>::value(entry_start_position_or_hash),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
        rt::local!(no_hash, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            no_hash,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _no_hash = rt::guard(no_hash);
        rt::local!(add_entry, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            add_entry,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _add_entry = rt::guard(add_entry);
        rt::local!(store_new_entry, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            store_new_entry,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _store_new_entry = rt::guard(store_new_entry);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, not_found);
        // If the key is a Smi, we know the hash has been computed.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value(key)),
            )),
            add_entry,
            goto_hint::kNone,
        );
        // If we have a hash code, we can start adding the new entry.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrGreaterThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(
                    entry_start_position_or_hash,
                )),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    0,
                )),
            )),
            add_entry,
            goto_hint::kNone,
        );
        // Otherwise, go to runtime to compute the hash code.
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            entry_start_position_or_hash,
            CodeStubAssembler::SmiUntag(
                &raw mut (*this).base.base,
                Self::CallGetOrCreateHashRaw(
                    this,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<JSAny>::value(key),
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, add_entry);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, add_entry);
        rt::local!(number_of_buckets, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            number_of_buckets,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _number_of_buckets = rt::guard(number_of_buckets);
        rt::local!(occupancy, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            occupancy,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _occupancy = rt::guard(occupancy);
        // Check we have enough space for the entry.
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            number_of_buckets,
            CodeStubAssembler::PositiveSmiUntag(
                &raw mut (*this).base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::UnsafeLoadFixedArrayElement(
                        &raw mut (*this).base.base,
                        TNode::<FixedArray>::new_T::<OrderedHashSet>(table),
                        OrderedHashTable::<OrderedHashSet, 1>::NumberOfBucketsIndex::<{ OrderedHashSet::kPrefixSize }>(
                        ),
                        0,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        let capacity = CodeAssembler::WordShl(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(number_of_buckets)),
            1,
        );
        let number_of_elements = CodeStubAssembler::LoadAndUntagPositiveSmiObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<OrderedHashSet>(table),
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElementsOffset::<{ OrderedHashSet::kPrefixSize }>(),
        );
        let number_of_deleted = CodeStubAssembler::PositiveSmiUntag(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<OrderedHashSet>(table),
                    OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElementsOffset::<
                        { OrderedHashSet::kPrefixSize },
                    >(),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            occupancy,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                number_of_elements,
                number_of_deleted,
            ),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(TypedCodeAssemblerVariable::<IntPtrT>::value(occupancy)),
                capacity,
            )),
            store_new_entry,
            goto_hint::kNone,
        );
        // We do not have enough space, grow the table and reload the relevant
        // fields.
        TypedCodeAssemblerVariable::<OrderedHashSet>::op_assign(
            table_var,
            __Cr_function_7c2b3::<TNode<OrderedHashSet>>::call(grow),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            number_of_buckets,
            CodeStubAssembler::PositiveSmiUntag(
                &raw mut (*this).base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeStubAssembler::UnsafeLoadFixedArrayElement(
                        &raw mut (*this).base.base,
                        TNode::<FixedArray>::new_T::<OrderedHashSet>(
                            TypedCodeAssemblerVariable::<OrderedHashSet>::value(table_var),
                        ),
                        OrderedHashTable::<OrderedHashSet, 1>::NumberOfBucketsIndex::<{ OrderedHashSet::kPrefixSize }>(
                        ),
                        0,
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            ),
        );
        let new_number_of_elements = CodeStubAssembler::LoadAndUntagPositiveSmiObjectField(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<OrderedHashSet>(TypedCodeAssemblerVariable::<OrderedHashSet>::value(
                table_var,
            )),
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElementsOffset::<{ OrderedHashSet::kPrefixSize }>(),
        );
        let new_number_of_deleted = CodeStubAssembler::PositiveSmiUntag(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<OrderedHashSet>(TypedCodeAssemblerVariable::<OrderedHashSet>::value(
                        table_var,
                    )),
                    OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElementsOffset::<
                        { OrderedHashSet::kPrefixSize },
                    >(),
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            occupancy,
            CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                new_number_of_elements,
                new_number_of_deleted,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, store_new_entry);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, store_new_entry);
        Self::StoreOrderedHashTableNewEntry::<
            OrderedHashSet,
            1,
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
            { OrderedHashSet::kPrefixSize },
        >(
            this,
            TypedCodeAssemblerVariable::<OrderedHashSet>::value(table_var),
            TypedCodeAssemblerVariable::<IntPtrT>::value(entry_start_position_or_hash),
            TypedCodeAssemblerVariable::<IntPtrT>::value(number_of_buckets),
            TypedCodeAssemblerVariable::<IntPtrT>::value(occupancy),
            store_at_new_entry,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, done);
        TypedCodeAssemblerVariable::<OrderedHashSet>::value(table_var)
    }

    pub unsafe fn TableSet(
        this: *mut Self,
        context: TNode<Context>,
        receiver: TNode<JSMap>,
        table: TNode<OrderedHashMap>,
        mut key: *mut TypedCodeAssemblerVariable<JSAny>,
        value: TNode<JSAny>,
    ) {
        rt::local!(grow, __Cr_function_7c2b3<TNode<OrderedHashMap>>);
        __Cr_function_7c2b3::<TNode<OrderedHashMap>>::__Cr_ctor_Lambda_void_Lambda_647_85b34(
            grow,
            CollectionsBuiltinsAssembler_TableSet_Lambda_1764 { this_: this, context, receiver },
        );
        let _grow = rt::guard(grow);
        rt::local!(store_at_new_entry, __Cr_function_fn_38493);
        __Cr_function_fn_38493::__Cr_ctor_Lambda_void_Lambda_647_3f5c4(
            store_at_new_entry,
            CollectionsBuiltinsAssembler_TableSet_Lambda_1770 { this_: this, key: &raw mut key, value },
        );
        let _store_at_new_entry = rt::guard(store_at_new_entry);
        rt::local!(store_at_existing_entry, __Cr_function_fn_38493);
        __Cr_function_fn_38493::__Cr_ctor_Lambda_void_Lambda_647_e4a5e(
            store_at_existing_entry,
            CollectionsBuiltinsAssembler_TableSet_Lambda_1777 { this_: this, value },
        );
        let _store_at_existing_entry = rt::guard(store_at_existing_entry);
        Self::AddToOrderedHashTable_OrderedHashMap(this, table, key, grow, store_at_new_entry, store_at_existing_entry);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_TableSet_Lambda_1764 {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub context: TNode<Context>,
    pub receiver: TNode<JSMap>,
}

impl CollectionsBuiltinsAssembler_TableSet_Lambda_1764 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<OrderedHashMap> {
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSMap, Object>(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            Runtime::kMapGrow,
            TNode::<Object>::new_T::<Context>((*this).context),
            (*this).receiver,
        );
        CollectionsBuiltinsAssembler::LoadTable((*this).this_, (*this).receiver)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_TableSet_Lambda_1770 {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key: *mut *mut TypedCodeAssemblerVariable<JSAny>,
    pub value: TNode<JSAny>,
}

impl CollectionsBuiltinsAssembler_TableSet_Lambda_1770 {
    #[inline]
    pub unsafe fn call(this: *const Self, tbl: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        CollectionsBuiltinsAssembler::UnsafeStoreKeyValueInOrderedHashMapEntry(
            (*this).this_,
            tbl,
            TNode::<Object>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value(*(*this).key)),
            TNode::<Object>::new_T::<JSAny>((*this).value),
            entry_start,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_TableSet_Lambda_1777 {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub value: TNode<JSAny>,
}

impl CollectionsBuiltinsAssembler_TableSet_Lambda_1777 {
    #[inline]
    pub unsafe fn call(this: *const Self, tbl: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        CollectionsBuiltinsAssembler::UnsafeStoreValueInOrderedHashMapEntry(
            (*this).this_,
            tbl,
            TNode::<Object>::new_T::<JSAny>((*this).value),
            entry_start,
        );
    }
}

impl Generate {
    pub unsafe fn MapPrototypeSet(state: *mut CodeAssemblerState) {
        rt::local!(assembler, MapPrototypeSetAssembler);
        MapPrototypeSetAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MapPrototypeSet".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1786,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeSet);
        MapPrototypeSetAssembler::GenerateMapPrototypeSetImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeSetAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeSetAssembler_vtable {
    pub destroy: unsafe fn(*mut MapPrototypeSetAssembler),
    pub delete: unsafe fn(*mut MapPrototypeSetAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut MapPrototypeSetAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut MapPrototypeSetAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut MapPrototypeSetAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for MapPrototypeSetAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeSetAssembler) { MapPrototypeSetAssembler::dtor(this) }
}

pub static MapPrototypeSetAssembler_VTABLE: rt::Const<(rt::VTable<MapPrototypeSetAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeSetAssembler_vtable {
            destroy: MapPrototypeSetAssembler::dtor,
            delete: |p0| unsafe {
                MapPrototypeSetAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl MapPrototypeSetAssembler {
    pub unsafe fn GenerateMapPrototypeSetImpl(this: *mut Self) {
        let orig_receiver = Self::Parameter_JSAny(
            this,
            Builtin_MapPrototypeSet_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2444a.p() }),
        );
        let original_key = Self::Parameter_JSAny(
            this,
            Builtin_MapPrototypeSet_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fa1f2.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            Builtin_MapPrototypeSet_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0d438.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_MapPrototypeSet_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3204b.p() }),
        );
        rt::local!(key, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor_T::<{ PhiMachineRepresentationOf_JSAny }>(
            key,
            original_key,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _key = rt::guard(key);
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(orig_receiver),
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.set".as_ptr(),
        );
        let receiver =
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSMap_JSMap(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ));
        CollectionsBuiltinsAssembler::TableSet(
            this as *mut CollectionsBuiltinsAssembler,
            context,
            receiver,
            CollectionsBuiltinsAssembler::LoadTable(this as *mut CollectionsBuiltinsAssembler, receiver),
            key,
            value,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSMap>(receiver),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MapPrototypeSetAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_MapPrototypeSet_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_MapPrototypeSet_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn MapPrototypeGetOrInsert(state: *mut CodeAssemblerState) {
        rt::local!(assembler, MapPrototypeGetOrInsertAssembler);
        MapPrototypeGetOrInsertAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MapPrototypeGetOrInsert".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1802,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeGetOrInsert);
        MapPrototypeGetOrInsertAssembler::GenerateMapPrototypeGetOrInsertImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetOrInsertAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetOrInsertAssembler_vtable {
    pub destroy: unsafe fn(*mut MapPrototypeGetOrInsertAssembler),
    pub delete: unsafe fn(*mut MapPrototypeGetOrInsertAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut MapPrototypeGetOrInsertAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut MapPrototypeGetOrInsertAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut MapPrototypeGetOrInsertAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for MapPrototypeGetOrInsertAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeGetOrInsertAssembler) { MapPrototypeGetOrInsertAssembler::dtor(this) }
}

pub static MapPrototypeGetOrInsertAssembler_VTABLE: rt::Const<(rt::VTable<MapPrototypeGetOrInsertAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeGetOrInsertAssembler_vtable {
            destroy: MapPrototypeGetOrInsertAssembler::dtor,
            delete: |p0| unsafe {
                MapPrototypeGetOrInsertAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl MapPrototypeGetOrInsertAssembler {
    pub unsafe fn GenerateMapPrototypeGetOrInsertImpl(this: *mut Self) {
        let orig_receiver = Self::Parameter_JSAny(
            this,
            Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5bdc6.p() }),
        );
        let original_key = Self::Parameter_JSAny(
            this,
            Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_aafc5.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e1d8b.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c6d00.p() }),
        );
        rt::local!(key, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor_T::<{ PhiMachineRepresentationOf_JSAny }>(
            key,
            original_key,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _key = rt::guard(key);
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(orig_receiver),
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.getOrInsert".as_ptr(),
        );
        let receiver =
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSMap_JSMap(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ));
        rt::local!(res, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor::<{ PhiMachineRepresentationOf_JSAny }>(
            res,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _res = rt::guard(res);
        rt::local!(grow, __Cr_function_7c2b3<TNode<OrderedHashMap>>);
        __Cr_function_7c2b3::<TNode<OrderedHashMap>>::__Cr_ctor_Lambda_void_Lambda_647_0e0a7(
            grow,
            MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1815 {
                this_: this,
                context,
                receiver,
            },
        );
        let _grow = rt::guard(grow);
        rt::local!(store_at_new_entry, __Cr_function_fn_38493);
        __Cr_function_fn_38493::__Cr_ctor_Lambda_void_Lambda_647_ae2c9(
            store_at_new_entry,
            MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1821 {
                this_: this,
                key,
                value,
                res,
            },
        );
        let _store_at_new_entry = rt::guard(store_at_new_entry);
        rt::local!(load_at_existing_entry, __Cr_function_fn_38493);
        __Cr_function_fn_38493::__Cr_ctor_Lambda_void_Lambda_647_efc4f(
            load_at_existing_entry,
            MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1829 {
                this_: this,
                value,
                res,
            },
        );
        let _load_at_existing_entry = rt::guard(load_at_existing_entry);
        CollectionsBuiltinsAssembler::AddToOrderedHashTable_OrderedHashMap(
            this as *mut CollectionsBuiltinsAssembler,
            CollectionsBuiltinsAssembler::LoadTable(this as *mut CollectionsBuiltinsAssembler, receiver),
            key,
            grow,
            store_at_new_entry,
            load_at_existing_entry,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value(res)),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MapPrototypeGetOrInsertAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1815 {
    pub this_: *mut MapPrototypeGetOrInsertAssembler,
    pub context: TNode<Context>,
    pub receiver: TNode<JSMap>,
}

impl MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1815 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<OrderedHashMap> {
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSMap, Object>(
            &raw mut (*(*this).this_).base.base.base.base_CodeAssembler,
            Runtime::kMapGrow,
            TNode::<Object>::new_T::<Context>((*this).context),
            (*this).receiver,
        );
        CollectionsBuiltinsAssembler::LoadTable((*this).this_ as *mut CollectionsBuiltinsAssembler, (*this).receiver)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1821 {
    pub this_: *mut MapPrototypeGetOrInsertAssembler,
    pub key: *mut TypedCodeAssemblerVariable<JSAny>,
    pub value: TNode<JSAny>,
    pub res: *mut TypedCodeAssemblerVariable<JSAny>,
}

impl MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1821 {
    #[inline]
    pub unsafe fn call(this: *const Self, tbl: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        CollectionsBuiltinsAssembler::UnsafeStoreKeyValueInOrderedHashMapEntry(
            (*this).this_ as *mut CollectionsBuiltinsAssembler,
            tbl,
            TNode::<Object>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value((*this).key)),
            TNode::<Object>::new_T::<JSAny>((*this).value),
            entry_start,
        );
        TypedCodeAssemblerVariable::<JSAny>::op_assign((*this).res, (*this).value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1829 {
    pub this_: *mut MapPrototypeGetOrInsertAssembler,
    pub value: TNode<JSAny>,
    pub res: *mut TypedCodeAssemblerVariable<JSAny>,
}

impl MapPrototypeGetOrInsertAssembler_GenerateMapPrototypeGetOrInsertImpl_Lambda_1829 {
    #[inline]
    pub unsafe fn call(this: *const Self, tbl: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        TypedCodeAssemblerVariable::<JSAny>::op_assign(
            (*this).res,
            <CodeAssembler_CheckedNode<Union_Smi_HeapNumber_bc61, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<
                Union_Smi_HeapNumber_bc61,
            >(
                &raw mut (*(*this).this_).base.base.base.base_CodeAssembler,
                CollectionsBuiltinsAssembler::LoadValueFromOrderedHashMapEntry(
                    (*this).this_ as *mut CollectionsBuiltinsAssembler,
                    tbl,
                    entry_start,
                    check_bounds::kAlways,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
    }
}

impl Generate {
    pub unsafe fn MapPrototypeGetOrInsertComputed(state: *mut CodeAssemblerState) {
        rt::local!(assembler, MapPrototypeGetOrInsertComputedAssembler);
        MapPrototypeGetOrInsertComputedAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MapPrototypeGetOrInsertComputed".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1840,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base,
            builtin::MapPrototypeGetOrInsertComputed,
        );
        MapPrototypeGetOrInsertComputedAssembler::GenerateMapPrototypeGetOrInsertComputedImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetOrInsertComputedAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetOrInsertComputedAssembler_vtable {
    pub destroy: unsafe fn(*mut MapPrototypeGetOrInsertComputedAssembler),
    pub delete: unsafe fn(*mut MapPrototypeGetOrInsertComputedAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut MapPrototypeGetOrInsertComputedAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut MapPrototypeGetOrInsertComputedAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable: unsafe fn(
        *mut MapPrototypeGetOrInsertComputedAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
    ) -> TNode<HeapObject>,
}

impl rt::Destroy for MapPrototypeGetOrInsertComputedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeGetOrInsertComputedAssembler) {
        MapPrototypeGetOrInsertComputedAssembler::dtor(this)
    }
}

pub static MapPrototypeGetOrInsertComputedAssembler_VTABLE: rt::Const<(
    rt::VTable<MapPrototypeGetOrInsertComputedAssembler_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MapPrototypeGetOrInsertComputedAssembler_vtable {
        destroy: MapPrototypeGetOrInsertComputedAssembler::dtor,
        delete: |p0| unsafe {
            MapPrototypeGetOrInsertComputedAssembler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                p0 as *mut CollectionsBuiltinsAssembler,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
            CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                p0 as *mut CollectionsBuiltinsAssembler,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        AllocateTable: |p0, p1, p2| unsafe {
            CollectionsBuiltinsAssembler::AllocateTable(p0 as *mut CollectionsBuiltinsAssembler, p1, rt::same_bytes(p2))
        },
    },
},));

impl MapPrototypeGetOrInsertComputedAssembler {
    pub unsafe fn GenerateMapPrototypeGetOrInsertComputedImpl(this: *mut Self) {
        let orig_receiver = Self::Parameter_JSAny(
            this,
            Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cf7e2.p() }),
        );
        let original_key = Self::Parameter_JSAny(
            this,
            Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2d957.p() }),
        );
        let callback = Self::Parameter_JSAny(
            this,
            Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor::kCallbackfn,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9d553.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3e488.p() }),
        );
        rt::local!(key, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor_T::<{ PhiMachineRepresentationOf_JSAny }>(
            key,
            original_key,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _key = rt::guard(key);
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(orig_receiver),
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.getOrInsertComputed".as_ptr(),
        );
        let receiver =
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSMap_JSMap(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ));
        CodeStubAssembler::ThrowIfNotCallable(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(callback),
            c"Map.prototype.getOrInsertComputed".as_ptr(),
        );
        rt::local!(if_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_found = rt::guard(if_found);
        rt::local!(if_not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_not_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_found = rt::guard(if_not_found);
        let res = TNode::<Object>::new_T::<JSAny>(CollectionsBuiltinsAssembler::TableGetIfExists(
            this as *mut CollectionsBuiltinsAssembler,
            context,
            receiver,
            CollectionsBuiltinsAssembler::LoadTable(this as *mut CollectionsBuiltinsAssembler, receiver),
            TNode::<Object>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value(key)),
            if_found,
            if_not_found,
        ));
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_found);
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base.base_CodeAssembler, res);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_not_found);
        TypedCodeAssemblerVariable::<JSAny>::op_assign(
            key,
            CollectionsBuiltinsAssembler::NormalizeNumberKey(
                this as *mut CollectionsBuiltinsAssembler,
                TypedCodeAssemblerVariable::<JSAny>::value(key),
            ),
        );
        let value = CodeStubAssembler::Call_JSAny_TNode_JSAny(
            &raw mut (*this).base.base.base,
            context,
            callback,
            TNode::<JSAny>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base,
            )),
            TypedCodeAssemblerVariable::<JSAny>::value(key),
        );
        // NOTE: The Map may have been modified during execution of _callback_.
        // TODO(olivf): Add a fastcase similar to GetOrInsert for when it doesn't.

        CollectionsBuiltinsAssembler::TableSet(
            this as *mut CollectionsBuiltinsAssembler,
            context,
            receiver,
            CollectionsBuiltinsAssembler::LoadTable(this as *mut CollectionsBuiltinsAssembler, receiver),
            key,
            value,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSAny>(value),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr =
            &raw const MapPrototypeGetOrInsertComputedAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl CollectionsBuiltinsAssembler {
    /// Helper function to store a new entry when constructing sets from sets.
    /// This is a helper function to add a new entry to an ordered hash table,
    /// when we are adding new entries from a Set.
    pub unsafe fn AddNewToOrderedHashTable_OrderedHashSet(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        normalised_key: TNode<JSAny>,
        number_of_buckets: TNode<IntPtrT>,
        occupancy: TNode<IntPtrT>,
        store_at_new_entry: *const __Cr_function_fn_96454,
    ) {
        rt::local!(if_key_smi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_smi,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_smi = rt::guard(if_key_smi);
        rt::local!(if_key_string, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_string,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_string = rt::guard(if_key_string);
        rt::local!(if_key_heap_number, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_heap_number,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_heap_number = rt::guard(if_key_heap_number);
        rt::local!(if_key_bigint, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_bigint,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_bigint = rt::guard(if_key_bigint);
        rt::local!(if_key_other, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_other,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_other = rt::guard(if_key_other);
        rt::local!(call_store, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            call_store,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_store = rt::guard(call_store);
        rt::local!(hash, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            hash,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _hash = rt::guard(hash);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<JSAny>(normalised_key),
            )),
            if_key_smi,
            goto_hint::kNone,
        );
        let key_map = CodeStubAssembler::LoadMap(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                normalised_key,
                rt::EMPTY.as_ptr(),
            )),
        );
        let key_instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, key_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsStringInstanceType(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint16T>(key_instance_type),
            )),
            if_key_string,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsHeapNumberMap(
                &raw mut (*this).base.base,
                TNode::<Object>::new_T::<Map>(key_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_502d3.p() }),
            )),
            if_key_heap_number,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsBigIntInstanceType(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint16T>(key_instance_type),
            )),
            if_key_bigint,
            goto_hint::kNone,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, if_key_other);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_key_other);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            hash,
            CodeAssembler::Signed(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(Self::GetHash(
                        this,
                        <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                            JSAny,
                        >(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            normalised_key,
                            rt::EMPTY.as_ptr(),
                        )),
                    )),
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, call_store);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_key_smi);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            hash,
            CodeAssembler::ChangeInt32ToIntPtr(
                &raw mut (*this).base.base.base_CodeAssembler,
                Self::ComputeUnseededHash(
                    this,
                    CodeStubAssembler::SmiUntag(
                        &raw mut (*this).base.base,
                        <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<JSAny>(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            normalised_key,
                            rt::EMPTY.as_ptr(),
                        )),
                    ),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, call_store);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_key_string);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            hash,
            CodeAssembler::Signed(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(CodeStubAssembler::LoadNameHashAssumeComputed(
                        &raw mut (*this).base.base,
                        <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<JSAny>(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            normalised_key,
                            rt::EMPTY.as_ptr(),
                        )),
                    )),
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, call_store);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_key_heap_number);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            hash,
            CodeAssembler::Signed(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(Self::GetHash(
                        this,
                        <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                            JSAny,
                        >(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            normalised_key,
                            rt::EMPTY.as_ptr(),
                        )),
                    )),
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, call_store);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_key_bigint);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            hash,
            CodeAssembler::Signed(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(Self::GetHash(
                        this,
                        <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<
                            JSAny,
                        >(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            normalised_key,
                            rt::EMPTY.as_ptr(),
                        )),
                    )),
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, call_store);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, call_store);
        Self::StoreOrderedHashTableNewEntry::<
            OrderedHashSet,
            1,
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
            { OrderedHashSet::kPrefixSize },
        >(
            this,
            table,
            TypedCodeAssemblerVariable::<IntPtrT>::value(hash),
            number_of_buckets,
            occupancy,
            store_at_new_entry,
        );
    }

    /// Store payload (key, value, or both) in {table} at {entry}. Does not connect
    /// the bucket chain and update the bucket head.
    pub unsafe fn StoreValueInOrderedHashMapEntry(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        value: TNode<Object>,
        entry_start: TNode<IntPtrT>,
        check_bounds: CheckBounds,
    ) {
        CodeStubAssembler::StoreFixedArrayElement_IntPtrT_TNode_Object(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::new_T::<OrderedHashMap>(table),
            entry_start,
            value,
            UPDATE_WRITE_BARRIER,
            kTaggedSize.wrapping_mul(
                OrderedHashTable::<OrderedHashMap, 2>::HashTableStartIndex::<{ OrderedHashMap::kPrefixSize }>()
                    .wrapping_add(OrderedHashMap::kValueOffset),
            ),
            check_bounds,
        );
    }

    pub unsafe fn StoreKeyValueInOrderedHashMapEntry(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        key: TNode<Object>,
        value: TNode<Object>,
        entry_start: TNode<IntPtrT>,
        check_bounds: CheckBounds,
    ) {
        CodeStubAssembler::StoreFixedArrayElement_IntPtrT_TNode_Object(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::new_T::<OrderedHashMap>(table),
            entry_start,
            key,
            UPDATE_WRITE_BARRIER,
            kTaggedSize.wrapping_mul(OrderedHashTable::<OrderedHashMap, 2>::HashTableStartIndex::<
                { OrderedHashMap::kPrefixSize },
            >()),
            check_bounds,
        );
        Self::StoreValueInOrderedHashMapEntry(this, table, value, entry_start, check_bounds);
    }
}

impl Generate {
    pub unsafe fn MapPrototypeDelete(state: *mut CodeAssemblerState) {
        rt::local!(assembler, MapPrototypeDeleteAssembler);
        MapPrototypeDeleteAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MapPrototypeDelete".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            1987,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeDelete);
        MapPrototypeDeleteAssembler::GenerateMapPrototypeDeleteImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeDeleteAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeDeleteAssembler_vtable {
    pub destroy: unsafe fn(*mut MapPrototypeDeleteAssembler),
    pub delete: unsafe fn(*mut MapPrototypeDeleteAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut MapPrototypeDeleteAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut MapPrototypeDeleteAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut MapPrototypeDeleteAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for MapPrototypeDeleteAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeDeleteAssembler) { MapPrototypeDeleteAssembler::dtor(this) }
}

pub static MapPrototypeDeleteAssembler_VTABLE: rt::Const<(rt::VTable<MapPrototypeDeleteAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeDeleteAssembler_vtable {
            destroy: MapPrototypeDeleteAssembler::dtor,
            delete: |p0| unsafe {
                MapPrototypeDeleteAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl MapPrototypeDeleteAssembler {
    pub unsafe fn GenerateMapPrototypeDeleteImpl(this: *mut Self) {
        let receiver = Self::Parameter_Object(
            this,
            Builtin_MapPrototypeDelete_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a7a93.p() }),
        );
        let original_key = Self::Parameter_JSAny(
            this,
            Builtin_MapPrototypeDelete_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b3121.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_MapPrototypeDelete_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6bdc8.p() }),
        );
        rt::local!(key, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor_T::<{ PhiMachineRepresentationOf_JSAny }>(
            key,
            original_key,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _key = rt::guard(key);
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.delete".as_ptr(),
        );
        let table = CodeStubAssembler::LoadObjectField_OrderedHashMap(
            &raw mut (*this).base.base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSMap, base.table_) as i32,
        );
        rt::local!(entry_start_position_or_hash, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            entry_start_position_or_hash,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base.base_CodeAssembler, 0),
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _entry_start_position_or_hash = rt::guard(entry_start_position_or_hash);
        rt::local!(entry_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            entry_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _entry_found = rt::guard(entry_found);
        rt::local!(not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            not_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_found = rt::guard(not_found);
        CollectionsBuiltinsAssembler::TryLookupOrderedHashTableIndex_OrderedHashMap(
            this as *mut CollectionsBuiltinsAssembler,
            table,
            key,
            entry_start_position_or_hash,
            entry_found,
            not_found,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, not_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(
                &raw mut (*this).base.base.base,
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, entry_found);
        // If we found the entry, mark the entry as deleted.
        CollectionsBuiltinsAssembler::StoreKeyValueInOrderedHashMapEntry(
            this as *mut CollectionsBuiltinsAssembler,
            table,
            TNode::<Object>::new_T::<ReadOnly<HashTableHole>>(CodeStubAssembler::HashTableHoleConstant(
                &raw mut (*this).base.base.base,
            )),
            TNode::<Object>::new_T::<ReadOnly<HashTableHole>>(CodeStubAssembler::HashTableHoleConstant(
                &raw mut (*this).base.base.base,
            )),
            TypedCodeAssemblerVariable::<IntPtrT>::value(entry_start_position_or_hash),
            check_bounds::kAlways,
        );
        // Decrement the number of elements, increment the number of deleted elements.
        let number_of_elements = CodeStubAssembler::SmiSub(
            &raw mut (*this).base.base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base.base,
                    TNode::<HeapObject>::new_T::<OrderedHashMap>(table),
                    OrderedHashTable::<OrderedHashMap, 2>::NumberOfElementsOffset::<{ OrderedHashMap::kPrefixSize }>(),
                ),
                rt::EMPTY.as_ptr(),
            )),
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base.base_CodeAssembler, 1),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<OrderedHashMap>(table),
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElementsOffset::<{ OrderedHashMap::kPrefixSize }>(),
            number_of_elements,
        );
        let number_of_deleted = CodeStubAssembler::SmiAdd(
            &raw mut (*this).base.base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base.base,
                    TNode::<HeapObject>::new_T::<OrderedHashMap>(table),
                    OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElementsOffset::<
                        { OrderedHashMap::kPrefixSize },
                    >(),
                ),
                rt::EMPTY.as_ptr(),
            )),
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base.base_CodeAssembler, 1),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<OrderedHashMap>(table),
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElementsOffset::<{ OrderedHashMap::kPrefixSize }>(),
            number_of_deleted,
        );
        let number_of_buckets =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeStubAssembler::LoadFixedArrayElement(
                    &raw mut (*this).base.base.base,
                    TNode::<FixedArray>::new_T::<OrderedHashMap>(table),
                    OrderedHashTable::<OrderedHashMap, 2>::NumberOfBucketsIndex::<{ OrderedHashMap::kPrefixSize }>(),
                    0,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // If there fewer elements than #buckets / 2, shrink the table.
        rt::local!(shrink, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            shrink,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _shrink = rt::guard(shrink);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiLessThan(
                &raw mut (*this).base.base.base,
                CodeStubAssembler::SmiAdd(&raw mut (*this).base.base.base, number_of_elements, number_of_elements),
                number_of_buckets,
            )),
            shrink,
            goto_hint::kNone,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, shrink);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            Runtime::kMapShrink,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base)),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MapPrototypeDeleteAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_MapPrototypeDelete_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_MapPrototypeDelete_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_MapPrototypeDelete_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn SetPrototypeAdd(state: *mut CodeAssemblerState) {
        rt::local!(assembler, SetPrototypeAddAssembler);
        SetPrototypeAddAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetPrototypeAdd".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2044,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::SetPrototypeAdd);
        SetPrototypeAddAssembler::GenerateSetPrototypeAddImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeAddAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeAddAssembler_vtable {
    pub destroy: unsafe fn(*mut SetPrototypeAddAssembler),
    pub delete: unsafe fn(*mut SetPrototypeAddAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut SetPrototypeAddAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut SetPrototypeAddAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut SetPrototypeAddAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for SetPrototypeAddAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrototypeAddAssembler) { SetPrototypeAddAssembler::dtor(this) }
}

pub static SetPrototypeAddAssembler_VTABLE: rt::Const<(rt::VTable<SetPrototypeAddAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetPrototypeAddAssembler_vtable {
            destroy: SetPrototypeAddAssembler::dtor,
            delete: |p0| unsafe {
                SetPrototypeAddAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl SetPrototypeAddAssembler {
    pub unsafe fn GenerateSetPrototypeAddImpl(this: *mut Self) {
        let receiver = Self::Parameter_Object(
            this,
            Builtin_SetPrototypeAdd_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_896bf.p() }),
        );
        let original_key = Self::Parameter_JSAny(
            this,
            Builtin_SetPrototypeAdd_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_174d9.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_SetPrototypeAdd_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6ff45.p() }),
        );
        rt::local!(key, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor_T::<{ PhiMachineRepresentationOf_JSAny }>(
            key,
            original_key,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _key = rt::guard(key);
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_SET_TYPE,
            c"Set.prototype.add".as_ptr(),
        );
        rt::local!(grow, __Cr_function_7c2b3<TNode<OrderedHashSet>>);
        __Cr_function_7c2b3::<TNode<OrderedHashSet>>::__Cr_ctor_Lambda_void_Lambda_647_53d96(
            grow,
            SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2053 { this_: this, context, receiver },
        );
        let _grow = rt::guard(grow);
        rt::local!(store_at_new_entry, __Cr_function_fn_96454);
        __Cr_function_fn_96454::__Cr_ctor_Lambda_void_Lambda_647_355d2(
            store_at_new_entry,
            SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2060 { this_: this, key },
        );
        let _store_at_new_entry = rt::guard(store_at_new_entry);
        rt::local!(store_at_existing_entry, __Cr_function_fn_96454);
        __Cr_function_fn_96454::__Cr_ctor_Lambda_void_Lambda_647_fb378(
            store_at_existing_entry,
            SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2066 { _empty: 0 },
        );
        let _store_at_existing_entry = rt::guard(store_at_existing_entry);
        let table = CodeStubAssembler::LoadObjectField_OrderedHashSet(
            &raw mut (*this).base.base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSSet, base.table_) as i32,
        );
        CollectionsBuiltinsAssembler::AddToOrderedHashTable_OrderedHashSet(
            this as *mut CollectionsBuiltinsAssembler,
            table,
            key,
            grow,
            store_at_new_entry,
            store_at_existing_entry,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base.base_CodeAssembler, receiver);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_SetPrototypeAdd_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_SetPrototypeAdd_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_SetPrototypeAdd_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SetPrototypeAddAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2053 {
    pub this_: *mut SetPrototypeAddAssembler,
    pub context: TNode<Context>,
    pub receiver: TNode<Object>,
}

impl SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2053 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<OrderedHashSet> {
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
            &raw mut (*(*this).this_).base.base.base.base_CodeAssembler,
            Runtime::kSetGrow,
            TNode::<Object>::new_T::<Context>((*this).context),
            (*this).receiver,
        );
        CodeStubAssembler::LoadObjectField_OrderedHashSet(
            &raw mut (*(*this).this_).base.base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*(*this).this_).base.base.base.base_CodeAssembler,
                (*this).receiver,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSSet, base.table_) as i32,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2060 {
    pub this_: *mut SetPrototypeAddAssembler,
    pub key: *mut TypedCodeAssemblerVariable<JSAny>,
}

impl SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2060 {
    #[inline]
    pub unsafe fn call(this: *const Self, table: TNode<OrderedHashSet>, entry_start: TNode<IntPtrT>) {
        CollectionsBuiltinsAssembler::UnsafeStoreKeyInOrderedHashSetEntry(
            (*this).this_ as *mut CollectionsBuiltinsAssembler,
            table,
            TNode::<Object>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value((*this).key)),
            entry_start,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeAddAssembler_GenerateSetPrototypeAddImpl_Lambda_2066 {
    pub _empty: u8,
}

impl CollectionsBuiltinsAssembler {
    /// Adds an element to a set if the element is not already in the set.
    pub unsafe fn AddToSetTable(
        this: *mut Self,
        context: TNode<Object>,
        table: TNode<OrderedHashSet>,
        original_key: TNode<JSAny>,
        method_name: TNode<String_>,
    ) -> TNode<OrderedHashSet> {
        rt::local!(key, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor_T::<{ PhiMachineRepresentationOf_JSAny }>(
            key,
            original_key,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _key = rt::guard(key);
        rt::local!(grow, __Cr_function_7c2b3<TNode<OrderedHashSet>>);
        __Cr_function_7c2b3::<TNode<OrderedHashSet>>::__Cr_ctor_Lambda_void_Lambda_647_c5916(
            grow,
            CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2082 { this_: this, context, table, method_name },
        );
        let _grow = rt::guard(grow);
        rt::local!(store_at_new_entry, __Cr_function_fn_96454);
        __Cr_function_fn_96454::__Cr_ctor_Lambda_void_Lambda_647_23270(
            store_at_new_entry,
            CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2091 { this_: this, key },
        );
        let _store_at_new_entry = rt::guard(store_at_new_entry);
        rt::local!(store_at_existing_entry, __Cr_function_fn_96454);
        __Cr_function_fn_96454::__Cr_ctor_Lambda_void_Lambda_647_a459f(
            store_at_existing_entry,
            CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2097 { _empty: 0 },
        );
        let _store_at_existing_entry = rt::guard(store_at_existing_entry);
        Self::AddToOrderedHashTable_OrderedHashSet(this, table, key, grow, store_at_new_entry, store_at_existing_entry)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2082 {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub context: TNode<Object>,
    pub table: TNode<OrderedHashSet>,
    pub method_name: TNode<String_>,
}

impl CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2082 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<OrderedHashSet> {
        let new_table =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_OrderedHashSet(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<OrderedHashSet, String_, Object>(
                    &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                    Runtime::kOrderedHashSetGrow,
                    (*this).context,
                    (*this).table,
                    (*this).method_name,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // TODO(v8:13556): check if the table is updated and remove pointer to the
        // new table.
        new_table
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2091 {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key: *mut TypedCodeAssemblerVariable<JSAny>,
}

impl CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2091 {
    #[inline]
    pub unsafe fn call(this: *const Self, table: TNode<OrderedHashSet>, entry_start: TNode<IntPtrT>) {
        CollectionsBuiltinsAssembler::UnsafeStoreKeyInOrderedHashSetEntry(
            (*this).this_,
            table,
            TNode::<Object>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value((*this).key)),
            entry_start,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_AddToSetTable_Lambda_2097 {
    pub _empty: u8,
}

impl CollectionsBuiltinsAssembler {
    pub unsafe fn StoreKeyInOrderedHashSetEntry(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        key: TNode<Object>,
        entry_start: TNode<IntPtrT>,
        check_bounds: CheckBounds,
    ) {
        CodeStubAssembler::StoreFixedArrayElement_IntPtrT_TNode_Object(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::new_T::<OrderedHashSet>(table),
            entry_start,
            key,
            UPDATE_WRITE_BARRIER,
            kTaggedSize.wrapping_mul(OrderedHashTable::<OrderedHashSet, 1>::HashTableStartIndex::<
                { OrderedHashSet::kPrefixSize },
            >()),
            check_bounds,
        );
    }

    pub unsafe fn LoadValueFromOrderedHashMapEntry(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        entry: TNode<IntPtrT>,
        check_bounds: CheckBounds,
    ) -> TNode<Union_Smi_HeapNumber_bc61> {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_5217_bbf2(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeStubAssembler::LoadFixedArrayElement_IntPtrT(
                &raw mut (*this).base.base,
                TNode::<FixedArray>::new_T::<OrderedHashMap>(table),
                entry,
                kTaggedSize.wrapping_mul(
                    OrderedHashTable::<OrderedHashMap, 2>::HashTableStartIndex::<{ OrderedHashMap::kPrefixSize }>()
                        .wrapping_add(OrderedHashMap::kValueOffset),
                ),
                check_bounds,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }
}

impl Generate {
    pub unsafe fn SetPrototypeDelete(state: *mut CodeAssemblerState) {
        rt::local!(assembler, SetPrototypeDeleteAssembler);
        SetPrototypeDeleteAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetPrototypeDelete".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2133,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::SetPrototypeDelete);
        SetPrototypeDeleteAssembler::GenerateSetPrototypeDeleteImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeDeleteAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeDeleteAssembler_vtable {
    pub destroy: unsafe fn(*mut SetPrototypeDeleteAssembler),
    pub delete: unsafe fn(*mut SetPrototypeDeleteAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut SetPrototypeDeleteAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut SetPrototypeDeleteAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut SetPrototypeDeleteAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for SetPrototypeDeleteAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrototypeDeleteAssembler) { SetPrototypeDeleteAssembler::dtor(this) }
}

pub static SetPrototypeDeleteAssembler_VTABLE: rt::Const<(rt::VTable<SetPrototypeDeleteAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetPrototypeDeleteAssembler_vtable {
            destroy: SetPrototypeDeleteAssembler::dtor,
            delete: |p0| unsafe {
                SetPrototypeDeleteAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl SetPrototypeDeleteAssembler {
    pub unsafe fn GenerateSetPrototypeDeleteImpl(this: *mut Self) {
        let receiver = Self::Parameter_Object(
            this,
            Builtin_SetPrototypeDelete_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1c9b3.p() }),
        );
        let key = Self::Parameter_JSAny(
            this,
            Builtin_SetPrototypeDelete_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_debd4.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_SetPrototypeDelete_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7044a.p() }),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_SET_TYPE,
            c"Set.prototype.delete".as_ptr(),
        );
        // This check breaks a known exploitation technique. See crbug.com/1263462
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<BoolT>>);
            __Cr_function_7c2b3::<TNode<BoolT>>::__Cr_ctor_Lambda_void_Lambda_647_1d82e(
                t_1.p(),
                SetPrototypeDeleteAssembler_GenerateSetPrototypeDeleteImpl_Lambda { this_: this, key: &raw const key },
            );
            CodeStubAssembler::internal_Check_function_fn_ref_i8_ptr_initializer_list_pair_TN_99e59(
                &raw mut (*this).base.base.base,
                t_1.live(),
                c"TaggedNotEqual(key, HashTableHoleConstant())".as_ptr(),
                initializer_list::<pair_TNode_Object_const_i8_ptr>::new(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c2891.p() }),
            );
        }
        let table = CodeStubAssembler::LoadObjectField_OrderedHashSet(
            &raw mut (*this).base.base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSMap, base.table_) as i32,
        );
        rt::local!(not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            not_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_found = rt::guard(not_found);
        let number_of_elements = CollectionsBuiltinsAssembler::DeleteFromSetTable(
            this as *mut CollectionsBuiltinsAssembler,
            TNode::<Object>::new_T::<Context>(context),
            table,
            key,
            not_found,
        );
        let number_of_buckets =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeStubAssembler::LoadFixedArrayElement(
                    &raw mut (*this).base.base.base,
                    TNode::<FixedArray>::new_T::<OrderedHashSet>(table),
                    OrderedHashTable::<OrderedHashSet, 1>::NumberOfBucketsIndex::<{ OrderedHashSet::kPrefixSize }>(),
                    0,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // If there fewer elements than #buckets / 2, shrink the table.
        rt::local!(shrink, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            shrink,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _shrink = rt::guard(shrink);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::SmiLessThan(
                &raw mut (*this).base.base.base,
                CodeStubAssembler::SmiAdd(&raw mut (*this).base.base.base, number_of_elements, number_of_elements),
                number_of_buckets,
            )),
            shrink,
            goto_hint::kNone,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, shrink);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_TNode_Object_1410::<Object>(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            Runtime::kSetShrink,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, not_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(
                &raw mut (*this).base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_SetPrototypeDelete_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_SetPrototypeDelete_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_SetPrototypeDelete_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SetPrototypeDeleteAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeDeleteAssembler_GenerateSetPrototypeDeleteImpl_Lambda {
    pub this_: *mut SetPrototypeDeleteAssembler,
    pub key: *const TNode<JSAny>,
}

impl SetPrototypeDeleteAssembler_GenerateSetPrototypeDeleteImpl_Lambda {
    /// This check breaks a known exploitation technique. See crbug.com/1263462
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        // This check breaks a known exploitation technique. See crbug.com/1263462
        CodeStubAssembler::TaggedNotEqual(
            &raw mut (*(*this).this_).base.base.base,
            TNode::<Union_Smi_Object_aab6>::new_T::<JSAny>(*(*this).key),
            TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<HashTableHole>>(CodeStubAssembler::HashTableHoleConstant(
                &raw mut (*(*this).this_).base.base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1eebc.p() }),
        )
    }
}

impl CollectionsBuiltinsAssembler {
    pub unsafe fn DeleteFromSetTable(
        this: *mut Self,
        context: TNode<Object>,
        table: TNode<OrderedHashSet>,
        original_key: TNode<JSAny>,
        not_found: *mut CodeAssemblerLabel,
    ) -> TNode<Smi> {
        rt::local!(entry_start_position_or_hash, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            entry_start_position_or_hash,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _entry_start_position_or_hash = rt::guard(entry_start_position_or_hash);
        rt::local!(entry_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            entry_found,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _entry_found = rt::guard(entry_found);
        rt::local!(key, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor_T::<{ PhiMachineRepresentationOf_JSAny }>(
            key,
            original_key,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _key = rt::guard(key);
        Self::TryLookupOrderedHashTableIndex_OrderedHashSet(
            this,
            table,
            key,
            entry_start_position_or_hash,
            entry_found,
            not_found,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, entry_found);
        // If we found the entry, mark the entry as deleted.
        Self::StoreKeyInOrderedHashSetEntry(
            this,
            table,
            TNode::<Object>::new_T::<ReadOnly<HashTableHole>>(CodeStubAssembler::HashTableHoleConstant(
                &raw mut (*this).base.base,
            )),
            TypedCodeAssemblerVariable::<IntPtrT>::value(entry_start_position_or_hash),
            check_bounds::kAlways,
        );
        // Decrement the number of elements, increment the number of deleted elements.
        let number_of_elements = CodeStubAssembler::SmiSub(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<OrderedHashSet>(table),
                    OrderedHashTable::<OrderedHashSet, 1>::NumberOfElementsOffset::<{ OrderedHashSet::kPrefixSize }>(),
                ),
                rt::EMPTY.as_ptr(),
            )),
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<OrderedHashSet>(table),
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElementsOffset::<{ OrderedHashSet::kPrefixSize }>(),
            number_of_elements,
        );
        let number_of_deleted = CodeStubAssembler::SmiAdd(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::new_T::<OrderedHashSet>(table),
                    OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElementsOffset::<
                        { OrderedHashSet::kPrefixSize },
                    >(),
                ),
                rt::EMPTY.as_ptr(),
            )),
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
        );
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<OrderedHashSet>(table),
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElementsOffset::<{ OrderedHashSet::kPrefixSize }>(),
            number_of_deleted,
        );
        number_of_elements
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-map.prototype.entries
    pub unsafe fn MapPrototypeEntries(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-map.prototype.entries
        rt::local!(assembler, MapPrototypeEntriesAssembler);
        MapPrototypeEntriesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MapPrototypeEntries".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2202,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeEntries);
        MapPrototypeEntriesAssembler::GenerateMapPrototypeEntriesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeEntriesAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeEntriesAssembler_vtable {
    pub destroy: unsafe fn(*mut MapPrototypeEntriesAssembler),
    pub delete: unsafe fn(*mut MapPrototypeEntriesAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut MapPrototypeEntriesAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut MapPrototypeEntriesAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut MapPrototypeEntriesAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for MapPrototypeEntriesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeEntriesAssembler) { MapPrototypeEntriesAssembler::dtor(this) }
}

pub static MapPrototypeEntriesAssembler_VTABLE: rt::Const<(rt::VTable<MapPrototypeEntriesAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeEntriesAssembler_vtable {
            destroy: MapPrototypeEntriesAssembler::dtor,
            delete: |p0| unsafe {
                MapPrototypeEntriesAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl MapPrototypeEntriesAssembler {
    pub unsafe fn GenerateMapPrototypeEntriesImpl(this: *mut Self) {
        let receiver = Self::Parameter_Object(
            this,
            Builtin_MapPrototypeEntries_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fe85f.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_MapPrototypeEntries_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3e38e.p() }),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.entries".as_ptr(),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<HeapObject>(
                CollectionsBuiltinsAssembler::AllocateJSCollectionIterator_JSMapIterator(
                    this as *mut CollectionsBuiltinsAssembler,
                    context,
                    Context::MAP_KEY_VALUE_ITERATOR_MAP_INDEX as i32,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base.base.base_CodeAssembler,
                            receiver,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MapPrototypeEntriesAssembler_VTABLE.0.0.slots as *const rt::Table;
        // https://tc39.es/ecma262/#sec-map.prototype.entries
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_MapPrototypeEntries_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-map.prototype.entries
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_MapPrototypeEntries_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-map.prototype.entries
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-get-map.prototype.size
    pub unsafe fn MapPrototypeGetSize(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-get-map.prototype.size
        rt::local!(assembler, MapPrototypeGetSizeAssembler);
        MapPrototypeGetSizeAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MapPrototypeGetSize".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2212,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeGetSize);
        MapPrototypeGetSizeAssembler::GenerateMapPrototypeGetSizeImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetSizeAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeGetSizeAssembler_vtable {
    pub destroy: unsafe fn(*mut MapPrototypeGetSizeAssembler),
    pub delete: unsafe fn(*mut MapPrototypeGetSizeAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut MapPrototypeGetSizeAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut MapPrototypeGetSizeAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut MapPrototypeGetSizeAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for MapPrototypeGetSizeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeGetSizeAssembler) { MapPrototypeGetSizeAssembler::dtor(this) }
}

pub static MapPrototypeGetSizeAssembler_VTABLE: rt::Const<(rt::VTable<MapPrototypeGetSizeAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeGetSizeAssembler_vtable {
            destroy: MapPrototypeGetSizeAssembler::dtor,
            delete: |p0| unsafe {
                MapPrototypeGetSizeAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl MapPrototypeGetSizeAssembler {
    pub unsafe fn GenerateMapPrototypeGetSizeImpl(this: *mut Self) {
        let receiver = Self::Parameter_Object(
            this,
            Builtin_MapPrototypeGetSize_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a656d.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_MapPrototypeGetSize_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3b847.p() }),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_MAP_TYPE,
            c"get Map.prototype.size".as_ptr(),
        );
        let table = CodeStubAssembler::LoadObjectField_OrderedHashMap(
            &raw mut (*this).base.base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSMap, base.table_) as i32,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeStubAssembler::LoadObjectField(
                &raw mut (*this).base.base.base,
                TNode::<HeapObject>::new_T::<OrderedHashMap>(table),
                OrderedHashTable::<OrderedHashMap, 2>::NumberOfElementsOffset::<{ OrderedHashMap::kPrefixSize }>(),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MapPrototypeGetSizeAssembler_VTABLE.0.0.slots as *const rt::Table;
        // https://tc39.es/ecma262/#sec-get-map.prototype.size
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_MapPrototypeGetSize_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-get-map.prototype.size
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_MapPrototypeGetSize_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-get-map.prototype.size
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-map.prototype.forEach
    pub unsafe fn MapPrototypeForEach(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-map.prototype.forEach
        rt::local!(assembler, MapPrototypeForEachAssembler);
        MapPrototypeForEachAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MapPrototypeForEach".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2223,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeForEach);
        MapPrototypeForEachAssembler::GenerateMapPrototypeForEachImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeForEachAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeForEachAssembler_vtable {
    pub destroy: unsafe fn(*mut MapPrototypeForEachAssembler),
    pub delete: unsafe fn(*mut MapPrototypeForEachAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut MapPrototypeForEachAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut MapPrototypeForEachAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut MapPrototypeForEachAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for MapPrototypeForEachAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeForEachAssembler) { MapPrototypeForEachAssembler::dtor(this) }
}

pub static MapPrototypeForEachAssembler_VTABLE: rt::Const<(rt::VTable<MapPrototypeForEachAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeForEachAssembler_vtable {
            destroy: MapPrototypeForEachAssembler::dtor,
            delete: |p0| unsafe {
                MapPrototypeForEachAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl MapPrototypeForEachAssembler {
    pub unsafe fn GenerateMapPrototypeForEachImpl(this: *mut Self) {
        let kMethodName: *const i8 = c"Map.prototype.forEach".as_ptr();
        let argc = Self::UncheckedParameter_Int32T(
            this,
            Builtin_MapPrototypeForEach_InterfaceDescriptor::kJSActualArgumentsCount,
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_MapPrototypeForEach_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_27031.p() }),
        );
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor(args, &raw mut (*this).base.base.base, argc);
        let receiver = CodeStubArguments::GetReceiver(args);
        let callback = CodeStubArguments::GetOptionalArgumentValue(args, 0);
        let this_arg = CodeStubArguments::GetOptionalArgumentValue(args, 1);
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(receiver),
            instance_types::JS_MAP_TYPE,
            kMethodName,
        );
        // Ensure that {callback} is actually callable.
        rt::local!(callback_not_callable, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            callback_not_callable,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _callback_not_callable = rt::guard(callback_not_callable);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base.base,
                TNode::<MaybeObject>::new_T::<JSAny>(callback),
            )),
            callback_not_callable,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCallable(
                &raw mut (*this).base.base.base,
                <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    callback,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            callback_not_callable,
            goto_hint::kNone,
        );
        rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_index,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base.base_CodeAssembler, 0),
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_index = rt::guard(var_index);
        rt::local!(var_table, TypedCodeAssemblerVariable<OrderedHashMap>);
        TypedCodeAssemblerVariable::<OrderedHashMap>::ctor_T::<{ PhiMachineRepresentationOf_OrderedHashMap }>(
            var_table,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_OrderedHashMap(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base.base,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base.base.base_CodeAssembler,
                        receiver,
                        rt::EMPTY.as_ptr(),
                    )),
                    offset_of!(JSMap, base.table_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_table = rt::guard(var_table);
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            loop_,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_index as *mut CodeAssemblerVariable, var_table as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        rt::local!(done_loop, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            done_loop,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done_loop = rt::guard(done_loop);
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, loop_);
        // Transition {table} and {index} if there was any modification to
        // the {receiver} while we're iterating.
        let mut index = TypedCodeAssemblerVariable::<IntPtrT>::value(var_index);
        let mut table = TypedCodeAssemblerVariable::<OrderedHashMap>::value(var_table);
        {
            rt::temp!(t_1, __Cr_function_fn_38493);
            let mut t_3 = CollectionsBuiltinsAssembler::Transition_OrderedHashMap(
                this as *mut CollectionsBuiltinsAssembler,
                table,
                index,
                {
                    __Cr_function_fn_38493::__Cr_ctor_Lambda_void_Lambda_647_0a1d0(
                        t_1.p(),
                        MapPrototypeForEachAssembler_GenerateMapPrototypeForEachImpl_Lambda { _empty: 0 },
                    );
                    t_1.live()
                },
            );
            tuple_6058::op_assign_36a8(&mut tie_0742(&raw mut table, &raw mut index), &raw mut t_3);
        }
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<JSAny>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut t_5 = CollectionsBuiltinsAssembler::NextSkipHashTableHoles_OrderedHashMap(
            this as *mut CollectionsBuiltinsAssembler,
            table,
            index,
            done_loop,
        );
        tuple_TNode_JSAny_ref_9775::op_assign_TNode_JSAny_9a46(
            &mut tie_TNode_JSAny_45f4(&raw mut entry_key, &raw mut entry_start_position, &raw mut index),
            &raw mut t_5,
        );
        // Load the entry value as well.
        let entry_value = TNode::<Object>::new_T::<Union_Smi_HeapNumber_bc61>(
            CollectionsBuiltinsAssembler::LoadValueFromOrderedHashMapEntry(
                this as *mut CollectionsBuiltinsAssembler,
                table,
                entry_start_position,
                check_bounds::kAlways,
            ),
        );
        // Invoke the {callback} passing the {entry_key}, {entry_value} and the
        // {receiver}.
        CodeStubAssembler::Call_TNode_Context_TNode_JSAny_TNode_JSAny_T_T_T_51::<Object, JSAny, JSAny>(
            &raw mut (*this).base.base.base,
            context,
            callback,
            this_arg,
            entry_value,
            entry_key,
            receiver,
        );
        // Continue with the next entry.
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(var_index, index);
        TypedCodeAssemblerVariable::<OrderedHashMap>::op_assign(var_table, table);
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, done_loop);
        CodeStubArguments::PopAndReturn(
            args,
            TNode::<JSAny>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base,
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, callback_not_callable);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSAny, Object>(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            Runtime::kThrowCalledNonCallable,
            TNode::<Object>::new_T::<Context>(context),
            callback,
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MapPrototypeForEachAssembler_VTABLE.0.0.slots as *const rt::Table;
        // https://tc39.es/ecma262/#sec-map.prototype.forEach
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_MapPrototypeForEach_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-map.prototype.forEach
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_MapPrototypeForEach_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-map.prototype.forEach
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeForEachAssembler_GenerateMapPrototypeForEachImpl_Lambda {
    pub _empty: u8,
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-map.prototype.keys
    pub unsafe fn MapPrototypeKeys(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-map.prototype.keys
        rt::local!(assembler, MapPrototypeKeysAssembler);
        MapPrototypeKeysAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MapPrototypeKeys".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2284,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeKeys);
        MapPrototypeKeysAssembler::GenerateMapPrototypeKeysImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeKeysAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeKeysAssembler_vtable {
    pub destroy: unsafe fn(*mut MapPrototypeKeysAssembler),
    pub delete: unsafe fn(*mut MapPrototypeKeysAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut MapPrototypeKeysAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut MapPrototypeKeysAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut MapPrototypeKeysAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for MapPrototypeKeysAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeKeysAssembler) { MapPrototypeKeysAssembler::dtor(this) }
}

pub static MapPrototypeKeysAssembler_VTABLE: rt::Const<(rt::VTable<MapPrototypeKeysAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeKeysAssembler_vtable {
            destroy: MapPrototypeKeysAssembler::dtor,
            delete: |p0| unsafe {
                MapPrototypeKeysAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl MapPrototypeKeysAssembler {
    pub unsafe fn GenerateMapPrototypeKeysImpl(this: *mut Self) {
        let receiver = Self::Parameter_Object(
            this,
            Builtin_MapPrototypeKeys_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_be5c5.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_MapPrototypeKeys_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8e5d5.p() }),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.keys".as_ptr(),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<HeapObject>(
                CollectionsBuiltinsAssembler::AllocateJSCollectionIterator_JSMapIterator(
                    this as *mut CollectionsBuiltinsAssembler,
                    context,
                    Context::MAP_KEY_ITERATOR_MAP_INDEX as i32,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base.base.base_CodeAssembler,
                            receiver,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MapPrototypeKeysAssembler_VTABLE.0.0.slots as *const rt::Table;
        // https://tc39.es/ecma262/#sec-map.prototype.keys
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_MapPrototypeKeys_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-map.prototype.keys
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_MapPrototypeKeys_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-map.prototype.keys
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-map.prototype.values
    pub unsafe fn MapPrototypeValues(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-map.prototype.values
        rt::local!(assembler, MapPrototypeValuesAssembler);
        MapPrototypeValuesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MapPrototypeValues".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2293,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::MapPrototypeValues);
        MapPrototypeValuesAssembler::GenerateMapPrototypeValuesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeValuesAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapPrototypeValuesAssembler_vtable {
    pub destroy: unsafe fn(*mut MapPrototypeValuesAssembler),
    pub delete: unsafe fn(*mut MapPrototypeValuesAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut MapPrototypeValuesAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut MapPrototypeValuesAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut MapPrototypeValuesAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for MapPrototypeValuesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPrototypeValuesAssembler) { MapPrototypeValuesAssembler::dtor(this) }
}

pub static MapPrototypeValuesAssembler_VTABLE: rt::Const<(rt::VTable<MapPrototypeValuesAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MapPrototypeValuesAssembler_vtable {
            destroy: MapPrototypeValuesAssembler::dtor,
            delete: |p0| unsafe {
                MapPrototypeValuesAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl MapPrototypeValuesAssembler {
    pub unsafe fn GenerateMapPrototypeValuesImpl(this: *mut Self) {
        let receiver = Self::Parameter_Object(
            this,
            Builtin_MapPrototypeValues_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_eca74.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_MapPrototypeValues_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2e8f2.p() }),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_MAP_TYPE,
            c"Map.prototype.values".as_ptr(),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<HeapObject>(
                CollectionsBuiltinsAssembler::AllocateJSCollectionIterator_JSMapIterator(
                    this as *mut CollectionsBuiltinsAssembler,
                    context,
                    Context::MAP_VALUE_ITERATOR_MAP_INDEX as i32,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base.base.base_CodeAssembler,
                            receiver,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MapPrototypeValuesAssembler_VTABLE.0.0.slots as *const rt::Table;
        // https://tc39.es/ecma262/#sec-map.prototype.values
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_MapPrototypeValues_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-map.prototype.values
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_MapPrototypeValues_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-map.prototype.values
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-%mapiteratorprototype%.next
    pub unsafe fn MapIteratorPrototypeNext(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-%mapiteratorprototype%.next
        rt::local!(assembler, MapIteratorPrototypeNextAssembler);
        MapIteratorPrototypeNextAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"MapIteratorPrototypeNext".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2303,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::MapIteratorPrototypeNext);
        MapIteratorPrototypeNextAssembler::GenerateMapIteratorPrototypeNextImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapIteratorPrototypeNextAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapIteratorPrototypeNextAssembler_vtable {
    pub destroy: unsafe fn(*mut MapIteratorPrototypeNextAssembler),
    pub delete: unsafe fn(*mut MapIteratorPrototypeNextAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut MapIteratorPrototypeNextAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut MapIteratorPrototypeNextAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut MapIteratorPrototypeNextAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for MapIteratorPrototypeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapIteratorPrototypeNextAssembler) { MapIteratorPrototypeNextAssembler::dtor(this) }
}

pub static MapIteratorPrototypeNextAssembler_VTABLE: rt::Const<
    (rt::VTable<MapIteratorPrototypeNextAssembler_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MapIteratorPrototypeNextAssembler_vtable {
        destroy: MapIteratorPrototypeNextAssembler::dtor,
        delete: |p0| unsafe {
            MapIteratorPrototypeNextAssembler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                p0 as *mut CollectionsBuiltinsAssembler,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
            CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                p0 as *mut CollectionsBuiltinsAssembler,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        AllocateTable: |p0, p1, p2| unsafe {
            CollectionsBuiltinsAssembler::AllocateTable(p0 as *mut CollectionsBuiltinsAssembler, p1, rt::same_bytes(p2))
        },
    },
},));

impl MapIteratorPrototypeNextAssembler {
    pub unsafe fn GenerateMapIteratorPrototypeNextImpl(this: *mut Self) {
        let kMethodName: *const i8 = c"Map Iterator.prototype.next".as_ptr();
        let maybe_receiver = Self::Parameter_Object(
            this,
            Builtin_MapIteratorPrototypeNext_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cfc03.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_MapIteratorPrototypeNext_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_73364.p() }),
        );
        // Ensure that {maybe_receiver} is actually a JSMapIterator.
        rt::local!(if_receiver_valid, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_receiver_valid,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_receiver_valid = rt::guard(if_receiver_valid);
        rt::local!(if_receiver_invalid, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_receiver_invalid,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_receiver_invalid = rt::guard(if_receiver_invalid);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base.base,
                TNode::<MaybeObject>::new_T::<Object>(maybe_receiver),
            )),
            if_receiver_invalid,
            goto_hint::kNone,
        );
        let receiver_instance_type = CodeStubAssembler::LoadInstanceType(
            &raw mut (*this).base.base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                maybe_receiver,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::new_T::<Uint16T>(receiver_instance_type),
                instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32,
            )),
            if_receiver_valid,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::new_T::<Uint16T>(receiver_instance_type),
                instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
            )),
            if_receiver_valid,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::new_T::<Uint16T>(receiver_instance_type),
                instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32,
            )),
            if_receiver_valid,
            if_receiver_invalid,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_receiver_invalid);
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            &raw mut (*this).base.base.base,
            context,
            message_template::kIncompatibleMethodReceiver,
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<String_>(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                kMethodName,
            )),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_124fd(maybe_receiver),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_receiver_valid);
        let receiver =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSMapIterator(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                maybe_receiver,
                rt::EMPTY.as_ptr(),
            ));
        // Check if the {receiver} is exhausted.
        rt::local!(var_done, TypedCodeAssemblerVariable<Boolean>);
        TypedCodeAssemblerVariable::<Boolean>::ctor_T::<{ PhiMachineRepresentationOf_Boolean }>(
            var_done,
            TNode::<Boolean>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base)),
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_done = rt::guard(var_done);
        rt::local!(var_value, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor_T::<{ PhiMachineRepresentationOf_Object }>(
            var_value,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base,
            )),
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_value = rt::guard(var_value);
        rt::local!(return_value, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            return_value,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_done as *mut CodeAssemblerVariable, var_value as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_value = rt::guard(return_value);
        rt::local!(return_entry, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_entry,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_entry = rt::guard(return_entry);
        rt::local!(return_end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_end,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _return_end = rt::guard(return_end);
        // Transition the {receiver} table if necessary.
        let mut table = TNode::<OrderedHashMap>::new();
        let mut index = TNode::<IntPtrT>::new();
        let mut t_2 = CollectionsBuiltinsAssembler::TransitionAndUpdate_JSMapIterator_OrderedHashMap(
            this as *mut CollectionsBuiltinsAssembler,
            receiver,
        );
        tuple_6058::op_assign_36a8(&mut tie_0742(&raw mut table, &raw mut index), &raw mut t_2);
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<Object>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        {
            let mut t_4 = CollectionsBuiltinsAssembler::NextSkipHashTableHoles_OrderedHashMap(
                this as *mut CollectionsBuiltinsAssembler,
                table,
                index,
                return_end,
            );
            tuple_TNode_Object_ref_472e::op_assign_TNode_JSAny_845c(
                &mut tie_TNode_Object_b16a(&raw mut entry_key, &raw mut entry_start_position, &raw mut index),
                &raw mut t_4,
            );
        }
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSMapIterator>(receiver),
            offset_of!(JSCollectionIterator, index_) as i32,
            CodeStubAssembler::SmiTag(&raw mut (*this).base.base.base, index),
        );
        TypedCodeAssemblerVariable::<Object>::op_assign(var_value, entry_key);
        TypedCodeAssemblerVariable::<Boolean>::op_assign(
            var_done,
            TNode::<Boolean>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(
                &raw mut (*this).base.base.base,
            )),
        );
        // Check how to return the {key} (depending on {receiver} type).
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::new_T::<Uint16T>(receiver_instance_type),
                instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
            )),
            return_value,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<Object>::op_assign(
            var_value,
            TNode::<Object>::new_T::<Union_Smi_HeapNumber_bc61>(
                CollectionsBuiltinsAssembler::LoadValueFromOrderedHashMapEntry(
                    this as *mut CollectionsBuiltinsAssembler,
                    table,
                    entry_start_position,
                    check_bounds::kAlways,
                ),
            ),
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::new_T::<Uint16T>(receiver_instance_type),
                instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32,
            )),
            return_value,
            return_entry,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, return_entry);
        let result = CodeStubAssembler::AllocateJSIteratorResultForEntry(
            &raw mut (*this).base.base.base,
            context,
            entry_key,
            TypedCodeAssemblerVariable::<Object>::value(var_value),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSObject>(result),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, return_value);
        let result = CodeStubAssembler::AllocateJSIteratorResult(
            &raw mut (*this).base.base.base,
            context,
            TypedCodeAssemblerVariable::<Object>::value(var_value),
            TypedCodeAssemblerVariable::<Boolean>::value(var_done),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSObject>(result),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, return_end);
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSMapIterator>(receiver),
            offset_of!(JSCollectionIterator, table_) as i32,
            root_index::kEmptyOrderedHashMap,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, return_value);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const MapIteratorPrototypeNextAssembler_VTABLE.0.0.slots as *const rt::Table;
        // https://tc39.es/ecma262/#sec-%mapiteratorprototype%.next
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_MapIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-%mapiteratorprototype%.next
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_MapIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-%mapiteratorprototype%.next
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn SetPrototypeHas(state: *mut CodeAssemblerState) {
        rt::local!(assembler, SetPrototypeHasAssembler);
        SetPrototypeHasAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetPrototypeHas".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2377,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::SetPrototypeHas);
        SetPrototypeHasAssembler::GenerateSetPrototypeHasImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeHasAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeHasAssembler_vtable {
    pub destroy: unsafe fn(*mut SetPrototypeHasAssembler),
    pub delete: unsafe fn(*mut SetPrototypeHasAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut SetPrototypeHasAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut SetPrototypeHasAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut SetPrototypeHasAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for SetPrototypeHasAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrototypeHasAssembler) { SetPrototypeHasAssembler::dtor(this) }
}

pub static SetPrototypeHasAssembler_VTABLE: rt::Const<(rt::VTable<SetPrototypeHasAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetPrototypeHasAssembler_vtable {
            destroy: SetPrototypeHasAssembler::dtor,
            delete: |p0| unsafe {
                SetPrototypeHasAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl SetPrototypeHasAssembler {
    pub unsafe fn GenerateSetPrototypeHasImpl(this: *mut Self) {
        let receiver = Self::Parameter_Object(
            this,
            Builtin_SetPrototypeHas_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0d524.p() }),
        );
        let key = Self::Parameter_JSAny(
            this,
            Builtin_SetPrototypeHas_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8f5ab.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_SetPrototypeHas_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_63560.p() }),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_SET_TYPE,
            c"Set.prototype.has".as_ptr(),
        );
        let table = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_OrderedHashSet(&mut CodeAssembler::Cast_T::<
            Object,
        >(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeStubAssembler::LoadObjectField(
                &raw mut (*this).base.base.base,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    receiver,
                    rt::EMPTY.as_ptr(),
                )),
                offset_of!(JSMap, base.table_) as i32,
            ),
            rt::EMPTY.as_ptr(),
        ));
        rt::local!(if_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_found = rt::guard(if_found);
        rt::local!(if_not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_not_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_found = rt::guard(if_not_found);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CollectionsBuiltinsAssembler::TableHasKey_TNode_OrderedHashSet(
                this as *mut CollectionsBuiltinsAssembler,
                TNode::<Object>::new_T::<Context>(context),
                table,
                key,
            )),
            if_found,
            if_not_found,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_not_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(
                &raw mut (*this).base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_SetPrototypeHas_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_SetPrototypeHas_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_SetPrototypeHas_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SetPrototypeHasAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl CollectionsBuiltinsAssembler {
    /// Checks if the set/map contains a key.
    pub unsafe fn TableHasKey_TNode_OrderedHashSet(
        this: *mut Self,
        context: TNode<Object>,
        table: TNode<OrderedHashSet>,
        key: TNode<JSAny>,
    ) -> TNode<BoolT> {
        let index = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<OrderedHashSet, JSAny, Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::FindOrderedHashSetEntry,
                context,
                table,
                key,
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeStubAssembler::SmiGreaterThanOrEqual(
            &raw mut (*this).base.base,
            index,
            CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
        )
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-set.prototype.entries
    pub unsafe fn SetPrototypeEntries(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-set.prototype.entries
        rt::local!(assembler, SetPrototypeEntriesAssembler);
        SetPrototypeEntriesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetPrototypeEntries".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2407,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::SetPrototypeEntries);
        SetPrototypeEntriesAssembler::GenerateSetPrototypeEntriesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeEntriesAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeEntriesAssembler_vtable {
    pub destroy: unsafe fn(*mut SetPrototypeEntriesAssembler),
    pub delete: unsafe fn(*mut SetPrototypeEntriesAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut SetPrototypeEntriesAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut SetPrototypeEntriesAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut SetPrototypeEntriesAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for SetPrototypeEntriesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrototypeEntriesAssembler) { SetPrototypeEntriesAssembler::dtor(this) }
}

pub static SetPrototypeEntriesAssembler_VTABLE: rt::Const<(rt::VTable<SetPrototypeEntriesAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetPrototypeEntriesAssembler_vtable {
            destroy: SetPrototypeEntriesAssembler::dtor,
            delete: |p0| unsafe {
                SetPrototypeEntriesAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl SetPrototypeEntriesAssembler {
    pub unsafe fn GenerateSetPrototypeEntriesImpl(this: *mut Self) {
        let receiver = Self::Parameter_Object(
            this,
            Builtin_SetPrototypeEntries_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1acea.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_SetPrototypeEntries_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_94e64.p() }),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_SET_TYPE,
            c"Set.prototype.entries".as_ptr(),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<HeapObject>(
                CollectionsBuiltinsAssembler::AllocateJSCollectionIterator_JSSetIterator(
                    this as *mut CollectionsBuiltinsAssembler,
                    context,
                    Context::SET_KEY_VALUE_ITERATOR_MAP_INDEX as i32,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base.base.base_CodeAssembler,
                            receiver,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_SetPrototypeEntries_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-set.prototype.entries
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_SetPrototypeEntries_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-set.prototype.entries
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SetPrototypeEntriesAssembler_VTABLE.0.0.slots as *const rt::Table;
        // https://tc39.es/ecma262/#sec-set.prototype.entries
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-get-set.prototype.size
    pub unsafe fn SetPrototypeGetSize(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-get-set.prototype.size
        rt::local!(assembler, SetPrototypeGetSizeAssembler);
        SetPrototypeGetSizeAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetPrototypeGetSize".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2417,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::SetPrototypeGetSize);
        SetPrototypeGetSizeAssembler::GenerateSetPrototypeGetSizeImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeGetSizeAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeGetSizeAssembler_vtable {
    pub destroy: unsafe fn(*mut SetPrototypeGetSizeAssembler),
    pub delete: unsafe fn(*mut SetPrototypeGetSizeAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut SetPrototypeGetSizeAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut SetPrototypeGetSizeAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut SetPrototypeGetSizeAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for SetPrototypeGetSizeAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrototypeGetSizeAssembler) { SetPrototypeGetSizeAssembler::dtor(this) }
}

pub static SetPrototypeGetSizeAssembler_VTABLE: rt::Const<(rt::VTable<SetPrototypeGetSizeAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetPrototypeGetSizeAssembler_vtable {
            destroy: SetPrototypeGetSizeAssembler::dtor,
            delete: |p0| unsafe {
                SetPrototypeGetSizeAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl SetPrototypeGetSizeAssembler {
    pub unsafe fn GenerateSetPrototypeGetSizeImpl(this: *mut Self) {
        let receiver = Self::Parameter_Object(
            this,
            Builtin_SetPrototypeGetSize_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8c4ee.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_SetPrototypeGetSize_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d294f.p() }),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_SET_TYPE,
            c"get Set.prototype.size".as_ptr(),
        );
        let table = CodeStubAssembler::LoadObjectField_OrderedHashSet(
            &raw mut (*this).base.base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                receiver,
                rt::EMPTY.as_ptr(),
            )),
            offset_of!(JSSet, base.table_) as i32,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeStubAssembler::LoadObjectField(
                &raw mut (*this).base.base.base,
                TNode::<HeapObject>::new_T::<OrderedHashSet>(table),
                OrderedHashTable::<OrderedHashSet, 1>::NumberOfElementsOffset::<{ OrderedHashSet::kPrefixSize }>(),
            ),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_SetPrototypeGetSize_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-get-set.prototype.size
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_SetPrototypeGetSize_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-get-set.prototype.size
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SetPrototypeGetSizeAssembler_VTABLE.0.0.slots as *const rt::Table;
        // https://tc39.es/ecma262/#sec-get-set.prototype.size
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-set.prototype.foreach
    pub unsafe fn SetPrototypeForEach(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-set.prototype.foreach
        rt::local!(assembler, SetPrototypeForEachAssembler);
        SetPrototypeForEachAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetPrototypeForEach".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2428,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::SetPrototypeForEach);
        SetPrototypeForEachAssembler::GenerateSetPrototypeForEachImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeForEachAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeForEachAssembler_vtable {
    pub destroy: unsafe fn(*mut SetPrototypeForEachAssembler),
    pub delete: unsafe fn(*mut SetPrototypeForEachAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut SetPrototypeForEachAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut SetPrototypeForEachAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut SetPrototypeForEachAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for SetPrototypeForEachAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrototypeForEachAssembler) { SetPrototypeForEachAssembler::dtor(this) }
}

pub static SetPrototypeForEachAssembler_VTABLE: rt::Const<(rt::VTable<SetPrototypeForEachAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetPrototypeForEachAssembler_vtable {
            destroy: SetPrototypeForEachAssembler::dtor,
            delete: |p0| unsafe {
                SetPrototypeForEachAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl SetPrototypeForEachAssembler {
    pub unsafe fn GenerateSetPrototypeForEachImpl(this: *mut Self) {
        let kMethodName: *const i8 = c"Set.prototype.forEach".as_ptr();
        let argc = Self::UncheckedParameter_Int32T(
            this,
            Builtin_SetPrototypeForEach_InterfaceDescriptor::kJSActualArgumentsCount,
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_SetPrototypeForEach_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2c121.p() }),
        );
        rt::local!(args, CodeStubArguments);
        CodeStubArguments::ctor(args, &raw mut (*this).base.base.base, argc);
        let receiver = CodeStubArguments::GetReceiver(args);
        let callback = CodeStubArguments::GetOptionalArgumentValue(args, 0);
        let this_arg = CodeStubArguments::GetOptionalArgumentValue(args, 1);
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(receiver),
            instance_types::JS_SET_TYPE,
            kMethodName,
        );
        // Ensure that {callback} is actually callable.
        rt::local!(callback_not_callable, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            callback_not_callable,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _callback_not_callable = rt::guard(callback_not_callable);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base.base,
                TNode::<MaybeObject>::new_T::<JSAny>(callback),
            )),
            callback_not_callable,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsCallable(
                &raw mut (*this).base.base.base,
                <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    callback,
                    rt::EMPTY.as_ptr(),
                )),
            )),
            callback_not_callable,
            goto_hint::kNone,
        );
        rt::local!(var_index, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_index,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base.base_CodeAssembler, 0),
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_index = rt::guard(var_index);
        rt::local!(var_table, TypedCodeAssemblerVariable<OrderedHashSet>);
        TypedCodeAssemblerVariable::<OrderedHashSet>::ctor_T::<{ PhiMachineRepresentationOf_OrderedHashSet }>(
            var_table,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_OrderedHashSet(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                CodeStubAssembler::LoadObjectField(
                    &raw mut (*this).base.base.base,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base.base.base_CodeAssembler,
                        receiver,
                        rt::EMPTY.as_ptr(),
                    )),
                    offset_of!(JSSet, base.table_) as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_table = rt::guard(var_table);
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            loop_,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_index as *mut CodeAssemblerVariable, var_table as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        rt::local!(done_loop, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            done_loop,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done_loop = rt::guard(done_loop);
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, loop_);
        // Transition {table} and {index} if there was any modification to
        // the {receiver} while we're iterating.
        let mut index = TypedCodeAssemblerVariable::<IntPtrT>::value(var_index);
        let mut table = TypedCodeAssemblerVariable::<OrderedHashSet>::value(var_table);
        {
            rt::temp!(t_1, __Cr_function_fn_96454);
            let mut t_3 = CollectionsBuiltinsAssembler::Transition_OrderedHashSet(
                this as *mut CollectionsBuiltinsAssembler,
                table,
                index,
                {
                    __Cr_function_fn_96454::__Cr_ctor_Lambda_void_Lambda_647_c9a76(
                        t_1.p(),
                        SetPrototypeForEachAssembler_GenerateSetPrototypeForEachImpl_Lambda { _empty: 0 },
                    );
                    t_1.live()
                },
            );
            tuple_a65e::op_assign_77bd(&mut tie_48a3(&raw mut table, &raw mut index), &raw mut t_3);
        }
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<JSAny>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        let mut t_5 = CollectionsBuiltinsAssembler::NextSkipHashTableHoles_OrderedHashSet(
            this as *mut CollectionsBuiltinsAssembler,
            table,
            index,
            done_loop,
        );
        tuple_TNode_JSAny_ref_9775::op_assign_TNode_JSAny_9a46(
            &mut tie_TNode_JSAny_45f4(&raw mut entry_key, &raw mut entry_start_position, &raw mut index),
            &raw mut t_5,
        );
        // Invoke the {callback} passing the {entry_key} (twice) and the {receiver}.
        CodeStubAssembler::Call_TNode_Context_TNode_JSAny_TNode_JSAny_T_T_T_51::<JSAny, JSAny, JSAny>(
            &raw mut (*this).base.base.base,
            context,
            callback,
            this_arg,
            entry_key,
            entry_key,
            receiver,
        );
        // Continue with the next entry.
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(var_index, index);
        TypedCodeAssemblerVariable::<OrderedHashSet>::op_assign(var_table, table);
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, done_loop);
        CodeStubArguments::PopAndReturn(
            args,
            TNode::<JSAny>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base,
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, callback_not_callable);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSAny, Object>(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            Runtime::kThrowCalledNonCallable,
            TNode::<Object>::new_T::<Context>(context),
            callback,
        );
        CodeAssembler::Unreachable(&raw mut (*this).base.base.base.base_CodeAssembler);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_SetPrototypeForEach_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-set.prototype.foreach
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SetPrototypeForEachAssembler_VTABLE.0.0.slots as *const rt::Table;
        // https://tc39.es/ecma262/#sec-set.prototype.foreach
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_SetPrototypeForEach_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-set.prototype.foreach
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeForEachAssembler_GenerateSetPrototypeForEachImpl_Lambda {
    pub _empty: u8,
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-set.prototype.values
    pub unsafe fn SetPrototypeValues(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-set.prototype.values
        rt::local!(assembler, SetPrototypeValuesAssembler);
        SetPrototypeValuesAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetPrototypeValues".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2484,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::SetPrototypeValues);
        SetPrototypeValuesAssembler::GenerateSetPrototypeValuesImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeValuesAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypeValuesAssembler_vtable {
    pub destroy: unsafe fn(*mut SetPrototypeValuesAssembler),
    pub delete: unsafe fn(*mut SetPrototypeValuesAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut SetPrototypeValuesAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut SetPrototypeValuesAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut SetPrototypeValuesAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for SetPrototypeValuesAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetPrototypeValuesAssembler) { SetPrototypeValuesAssembler::dtor(this) }
}

pub static SetPrototypeValuesAssembler_VTABLE: rt::Const<(rt::VTable<SetPrototypeValuesAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SetPrototypeValuesAssembler_vtable {
            destroy: SetPrototypeValuesAssembler::dtor,
            delete: |p0| unsafe {
                SetPrototypeValuesAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl SetPrototypeValuesAssembler {
    pub unsafe fn GenerateSetPrototypeValuesImpl(this: *mut Self) {
        let receiver = Self::Parameter_Object(
            this,
            Builtin_SetPrototypeValues_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f9ded.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_SetPrototypeValues_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1354f.p() }),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_SET_TYPE,
            c"Set.prototype.values".as_ptr(),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<HeapObject>(
                CollectionsBuiltinsAssembler::AllocateJSCollectionIterator_JSSetIterator(
                    this as *mut CollectionsBuiltinsAssembler,
                    context,
                    Context::SET_VALUE_ITERATOR_MAP_INDEX as i32,
                    <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(
                        &mut CodeAssembler::Cast_T::<Object>(
                            &raw mut (*this).base.base.base.base_CodeAssembler,
                            receiver,
                            rt::EMPTY.as_ptr(),
                        ),
                    ),
                ),
            ),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_SetPrototypeValues_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-set.prototype.values
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_SetPrototypeValues_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-set.prototype.values
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SetPrototypeValuesAssembler_VTABLE.0.0.slots as *const rt::Table;
        // https://tc39.es/ecma262/#sec-set.prototype.values
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl Generate {
    /// https://tc39.es/ecma262/#sec-%setiteratorprototype%.next
    pub unsafe fn SetIteratorPrototypeNext(state: *mut CodeAssemblerState) {
        // https://tc39.es/ecma262/#sec-%setiteratorprototype%.next
        rt::local!(assembler, SetIteratorPrototypeNextAssembler);
        SetIteratorPrototypeNextAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"SetIteratorPrototypeNext".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2494,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::SetIteratorPrototypeNext);
        SetIteratorPrototypeNextAssembler::GenerateSetIteratorPrototypeNextImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetIteratorPrototypeNextAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetIteratorPrototypeNextAssembler_vtable {
    pub destroy: unsafe fn(*mut SetIteratorPrototypeNextAssembler),
    pub delete: unsafe fn(*mut SetIteratorPrototypeNextAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut SetIteratorPrototypeNextAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut SetIteratorPrototypeNextAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut SetIteratorPrototypeNextAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for SetIteratorPrototypeNextAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut SetIteratorPrototypeNextAssembler) { SetIteratorPrototypeNextAssembler::dtor(this) }
}

pub static SetIteratorPrototypeNextAssembler_VTABLE: rt::Const<
    (rt::VTable<SetIteratorPrototypeNextAssembler_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SetIteratorPrototypeNextAssembler_vtable {
        destroy: SetIteratorPrototypeNextAssembler::dtor,
        delete: |p0| unsafe {
            SetIteratorPrototypeNextAssembler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                p0 as *mut CollectionsBuiltinsAssembler,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
            CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                p0 as *mut CollectionsBuiltinsAssembler,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        AllocateTable: |p0, p1, p2| unsafe {
            CollectionsBuiltinsAssembler::AllocateTable(p0 as *mut CollectionsBuiltinsAssembler, p1, rt::same_bytes(p2))
        },
    },
},));

impl SetIteratorPrototypeNextAssembler {
    pub unsafe fn GenerateSetIteratorPrototypeNextImpl(this: *mut Self) {
        let kMethodName: *const i8 = c"Set Iterator.prototype.next".as_ptr();
        let maybe_receiver = Self::Parameter_Object(
            this,
            Builtin_SetIteratorPrototypeNext_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3dd46.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_SetIteratorPrototypeNext_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2bf42.p() }),
        );
        // Ensure that {maybe_receiver} is actually a JSSetIterator.
        rt::local!(if_receiver_valid, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_receiver_valid,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_receiver_valid = rt::guard(if_receiver_valid);
        rt::local!(if_receiver_invalid, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_receiver_invalid,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _if_receiver_invalid = rt::guard(if_receiver_invalid);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base.base,
                TNode::<MaybeObject>::new_T::<Object>(maybe_receiver),
            )),
            if_receiver_invalid,
            goto_hint::kNone,
        );
        let receiver_instance_type = CodeStubAssembler::LoadInstanceType(
            &raw mut (*this).base.base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                maybe_receiver,
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::new_T::<Uint16T>(receiver_instance_type),
                instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32,
            )),
            if_receiver_valid,
            goto_hint::kNone,
        );
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::new_T::<Uint16T>(receiver_instance_type),
                instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32,
            )),
            if_receiver_valid,
            if_receiver_invalid,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_receiver_invalid);
        CodeStubAssembler::ThrowTypeError_optional_TNode_Object(
            &raw mut (*this).base.base.base,
            context,
            message_template::kIncompatibleMethodReceiver,
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_224b1::<String_>(CodeAssembler::StringConstant(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                kMethodName,
            )),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_T_389_124fd(maybe_receiver),
            __Cr_optional_15d95::<TNode<Object>>::__Cr_new_nullopt_t_7c9c5(nullopt),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_receiver_valid);
        let receiver = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSSetIterator_JSSetIterator(
            &mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                maybe_receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        // Check if the {receiver} is exhausted.
        rt::local!(var_done, TypedCodeAssemblerVariable<Boolean>);
        TypedCodeAssemblerVariable::<Boolean>::ctor_T::<{ PhiMachineRepresentationOf_Boolean }>(
            var_done,
            TNode::<Boolean>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base)),
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_done = rt::guard(var_done);
        rt::local!(var_value, TypedCodeAssemblerVariable<Object>);
        TypedCodeAssemblerVariable::<Object>::ctor_T::<{ PhiMachineRepresentationOf_Object }>(
            var_value,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base,
            )),
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _var_value = rt::guard(var_value);
        rt::local!(return_value, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            return_value,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_done as *mut CodeAssemblerVariable, var_value as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_value = rt::guard(return_value);
        rt::local!(return_entry, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_entry,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_entry = rt::guard(return_entry);
        rt::local!(return_end, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_end,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kDeferred,
        );
        let _return_end = rt::guard(return_end);
        // Transition the {receiver} table if necessary.
        let mut table = TNode::<OrderedHashSet>::new();
        let mut index = TNode::<IntPtrT>::new();
        let mut t_2 = CollectionsBuiltinsAssembler::TransitionAndUpdate_JSSetIterator_OrderedHashSet(
            this as *mut CollectionsBuiltinsAssembler,
            receiver,
        );
        tuple_a65e::op_assign_77bd(&mut tie_48a3(&raw mut table, &raw mut index), &raw mut t_2);
        // Read the next entry from the {table}, skipping holes.
        let mut entry_key = TNode::<Object>::new();
        let mut entry_start_position = TNode::<IntPtrT>::new();
        {
            let mut t_4 = CollectionsBuiltinsAssembler::NextSkipHashTableHoles_OrderedHashSet(
                this as *mut CollectionsBuiltinsAssembler,
                table,
                index,
                return_end,
            );
            tuple_TNode_Object_ref_472e::op_assign_TNode_JSAny_845c(
                &mut tie_TNode_Object_b16a(&raw mut entry_key, &raw mut entry_start_position, &raw mut index),
                &raw mut t_4,
            );
        }
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSSetIterator>(receiver),
            offset_of!(JSCollectionIterator, index_) as i32,
            CodeStubAssembler::SmiTag(&raw mut (*this).base.base.base, index),
        );
        TypedCodeAssemblerVariable::<Object>::op_assign(var_value, entry_key);
        TypedCodeAssemblerVariable::<Boolean>::op_assign(
            var_done,
            TNode::<Boolean>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(
                &raw mut (*this).base.base.base,
            )),
        );
        // Check how to return the {key} (depending on {receiver} type).
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::InstanceTypeEqual(
                &raw mut (*this).base.base.base,
                TNode::<Int32T>::new_T::<Uint16T>(receiver_instance_type),
                instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32,
            )),
            return_value,
            return_entry,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, return_entry);
        let result = CodeStubAssembler::AllocateJSIteratorResultForEntry(
            &raw mut (*this).base.base.base,
            context,
            TypedCodeAssemblerVariable::<Object>::value(var_value),
            TypedCodeAssemblerVariable::<Object>::value(var_value),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSObject>(result),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, return_value);
        let result = CodeStubAssembler::AllocateJSIteratorResult(
            &raw mut (*this).base.base.base,
            context,
            TypedCodeAssemblerVariable::<Object>::value(var_value),
            TypedCodeAssemblerVariable::<Boolean>::value(var_done),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSObject>(result),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, return_end);
        CodeStubAssembler::StoreObjectFieldRoot(
            &raw mut (*this).base.base.base,
            TNode::<HeapObject>::new_T::<JSSetIterator>(receiver),
            offset_of!(JSCollectionIterator, table_) as i32,
            root_index::kEmptyOrderedHashSet,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base.base_CodeAssembler, return_value);
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_SetIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-%setiteratorprototype%.next
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_SetIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // https://tc39.es/ecma262/#sec-%setiteratorprototype%.next
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const SetIteratorPrototypeNextAssembler_VTABLE.0.0.slots as *const rt::Table;
        // https://tc39.es/ecma262/#sec-%setiteratorprototype%.next
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl CollectionsBuiltinsAssembler {
    pub unsafe fn TryLookupOrderedHashTableIndex_OrderedHashMap(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        key: *mut TypedCodeAssemblerVariable<JSAny>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        if_entry_found: *mut CodeAssemblerLabel,
        if_not_found: *mut CodeAssemblerLabel,
    ) {
        rt::local!(if_key_smi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_smi,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_smi = rt::guard(if_key_smi);
        rt::local!(if_key_string, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_string,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_string = rt::guard(if_key_string);
        rt::local!(if_key_heap_number, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_heap_number,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_heap_number = rt::guard(if_key_heap_number);
        rt::local!(if_key_bigint, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_bigint,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_bigint = rt::guard(if_key_bigint);
        rt::local!(if_key_minus_0, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_minus_0,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_minus_0 = rt::guard(if_key_minus_0);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value(key)),
            )),
            if_key_smi,
            goto_hint::kNone,
        );
        let key_map = CodeStubAssembler::LoadMap(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<JSAny>::value(key),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsHeapNumberMap(
                &raw mut (*this).base.base,
                TNode::<Object>::new_T::<Map>(key_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0db83.p() }),
            )),
            if_key_heap_number,
            goto_hint::kNone,
        );
        let key_instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, key_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsStringInstanceType(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint16T>(key_instance_type),
            )),
            if_key_string,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsBigIntInstanceType(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint16T>(key_instance_type),
            )),
            if_key_bigint,
            goto_hint::kNone,
        );
        Self::FindOrderedHashTableEntryForOtherKey_OrderedHashMap(
            this,
            table,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<JSAny>::value(key),
                rt::EMPTY.as_ptr(),
            )),
            result,
            if_entry_found,
            if_not_found,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_key_string);
        {
            rt::local!(if_unique, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_unique,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_unique = rt::guard(if_unique);
            rt::local!(if_not_thin, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_not_thin,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_not_thin = rt::guard(if_not_thin);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsInternalizedStringInstanceType(
                    &raw mut (*this).base.base,
                    TNode::<Int32T>::new_T::<Uint16T>(key_instance_type),
                )),
                if_unique,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord32(
                    &raw mut (*this).base.base,
                    TNode::<Word32T>::new_T::<Uint16T>(key_instance_type),
                    kThinStringTagBit,
                )),
                if_not_thin,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<JSAny>::op_assign(
                key,
                TNode::<JSAny>::new_T::<String_>(CodeStubAssembler::LoadObjectField_String_(
                    &raw mut (*this).base.base,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<JSAny>::value(key),
                        rt::EMPTY.as_ptr(),
                    )),
                    offset_of!(ThinString, actual_) as i32,
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, if_unique);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, if_not_thin);
            TypedCodeAssemblerVariable::<JSAny>::op_assign(
                key,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSAny, Object>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        Runtime::kInternalizeString,
                        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(&raw mut (*this).base.base)),
                        TypedCodeAssemblerVariable::<JSAny>::value(key),
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, if_unique);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, if_unique);
            Self::FindOrderedHashTableEntryForStringKey_OrderedHashMap(
                this,
                table,
                <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<JSAny>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<JSAny>::value(key),
                    rt::EMPTY.as_ptr(),
                )),
                result,
                if_entry_found,
                if_not_found,
            );
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_key_heap_number);
        let number = CodeStubAssembler::LoadHeapNumberValue(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<JSAny>::value(key),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Float64Equal(
                &raw mut (*this).base.base.base_CodeAssembler,
                number,
                CodeAssembler::Float64Constant(&raw mut (*this).base.base.base_CodeAssembler, 0.0),
            )),
            if_key_minus_0,
            goto_hint::kNone,
        );
        // We know the value is zero, so we take the key to be Smi 0.
        // Another option would be to normalize to Smi here.
        Self::FindOrderedHashTableEntryForHeapNumberKey_OrderedHashMap(
            this,
            table,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapNumber(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<JSAny>::value(key),
                rt::EMPTY.as_ptr(),
            )),
            result,
            if_entry_found,
            if_not_found,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_key_minus_0);
        TypedCodeAssemblerVariable::<JSAny>::op_assign(
            key,
            TNode::<JSAny>::new_T::<Smi>(CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0)),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, if_key_smi);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_key_smi);
        Self::FindOrderedHashTableEntryForSmiKey_OrderedHashMap(
            this,
            table,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<JSAny>::value(key),
                rt::EMPTY.as_ptr(),
            )),
            result,
            if_entry_found,
            if_not_found,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_key_bigint);
        Self::FindOrderedHashTableEntryForBigIntKey_OrderedHashMap(
            this,
            table,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_BigInt(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<JSAny>::value(key),
                rt::EMPTY.as_ptr(),
            )),
            result,
            if_entry_found,
            if_not_found,
        );
    }

    pub unsafe fn TryLookupOrderedHashTableIndex_OrderedHashSet(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        key: *mut TypedCodeAssemblerVariable<JSAny>,
        result: *mut TypedCodeAssemblerVariable<IntPtrT>,
        if_entry_found: *mut CodeAssemblerLabel,
        if_not_found: *mut CodeAssemblerLabel,
    ) {
        rt::local!(if_key_smi, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_smi,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_smi = rt::guard(if_key_smi);
        rt::local!(if_key_string, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_string,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_string = rt::guard(if_key_string);
        rt::local!(if_key_heap_number, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_heap_number,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_heap_number = rt::guard(if_key_heap_number);
        rt::local!(if_key_bigint, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_bigint,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_bigint = rt::guard(if_key_bigint);
        rt::local!(if_key_minus_0, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_key_minus_0,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_key_minus_0 = rt::guard(if_key_minus_0);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedIsSmi(
                &raw mut (*this).base.base,
                TNode::<MaybeObject>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value(key)),
            )),
            if_key_smi,
            goto_hint::kNone,
        );
        let key_map = CodeStubAssembler::LoadMap(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<JSAny>::value(key),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsHeapNumberMap(
                &raw mut (*this).base.base,
                TNode::<Object>::new_T::<Map>(key_map),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_878ee.p() }),
            )),
            if_key_heap_number,
            goto_hint::kNone,
        );
        let key_instance_type = CodeStubAssembler::LoadMapInstanceType(&raw mut (*this).base.base, key_map);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsStringInstanceType(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint16T>(key_instance_type),
            )),
            if_key_string,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsBigIntInstanceType(
                &raw mut (*this).base.base,
                TNode::<Int32T>::new_T::<Uint16T>(key_instance_type),
            )),
            if_key_bigint,
            goto_hint::kNone,
        );
        Self::FindOrderedHashTableEntryForOtherKey_OrderedHashSet(
            this,
            table,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<JSAny>::value(key),
                rt::EMPTY.as_ptr(),
            )),
            result,
            if_entry_found,
            if_not_found,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_key_string);
        {
            rt::local!(if_unique, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_unique,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_unique = rt::guard(if_unique);
            rt::local!(if_not_thin, CodeAssemblerLabel);
            CodeAssemblerLabel::ctor(
                if_not_thin,
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssemblerLabel::kNonDeferred,
            );
            let _if_not_thin = rt::guard(if_not_thin);
            CodeAssembler::GotoIf(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsInternalizedStringInstanceType(
                    &raw mut (*this).base.base,
                    TNode::<Int32T>::new_T::<Uint16T>(key_instance_type),
                )),
                if_unique,
                goto_hint::kNone,
            );
            CodeAssembler::GotoIfNot(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsSetWord32(
                    &raw mut (*this).base.base,
                    TNode::<Word32T>::new_T::<Uint16T>(key_instance_type),
                    kThinStringTagBit,
                )),
                if_not_thin,
                goto_hint::kNone,
            );
            TypedCodeAssemblerVariable::<JSAny>::op_assign(
                key,
                TNode::<JSAny>::new_T::<String_>(CodeStubAssembler::LoadObjectField_String_(
                    &raw mut (*this).base.base,
                    <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        TypedCodeAssemblerVariable::<JSAny>::value(key),
                        rt::EMPTY.as_ptr(),
                    )),
                    offset_of!(ThinString, actual_) as i32,
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, if_unique);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, if_not_thin);
            TypedCodeAssemblerVariable::<JSAny>::op_assign(
                key,
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_1410::<JSAny, Object>(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        Runtime::kInternalizeString,
                        TNode::<Object>::new_T::<Smi>(CodeStubAssembler::NoContextConstant(&raw mut (*this).base.base)),
                        TypedCodeAssemblerVariable::<JSAny>::value(key),
                    ),
                    rt::EMPTY.as_ptr(),
                )),
            );
            CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, if_unique);
            CodeStubAssembler::Bind(&raw mut (*this).base.base, if_unique);
            Self::FindOrderedHashTableEntryForStringKey_OrderedHashSet(
                this,
                table,
                <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_String_(&mut CodeAssembler::Cast_T::<JSAny>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<JSAny>::value(key),
                    rt::EMPTY.as_ptr(),
                )),
                result,
                if_entry_found,
                if_not_found,
            );
        }
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_key_heap_number);
        let number = CodeStubAssembler::LoadHeapNumberValue(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<JSAny>::value(key),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Float64Equal(
                &raw mut (*this).base.base.base_CodeAssembler,
                number,
                CodeAssembler::Float64Constant(&raw mut (*this).base.base.base_CodeAssembler, 0.0),
            )),
            if_key_minus_0,
            goto_hint::kNone,
        );
        // We know the value is zero, so we take the key to be Smi 0.
        // Another option would be to normalize to Smi here.
        Self::FindOrderedHashTableEntryForHeapNumberKey_OrderedHashSet(
            this,
            table,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_HeapNumber(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<JSAny>::value(key),
                rt::EMPTY.as_ptr(),
            )),
            result,
            if_entry_found,
            if_not_found,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_key_minus_0);
        TypedCodeAssemblerVariable::<JSAny>::op_assign(
            key,
            TNode::<JSAny>::new_T::<Smi>(CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0)),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, if_key_smi);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_key_smi);
        Self::FindOrderedHashTableEntryForSmiKey_OrderedHashSet(
            this,
            table,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<JSAny>::value(key),
                rt::EMPTY.as_ptr(),
            )),
            result,
            if_entry_found,
            if_not_found,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_key_bigint);
        Self::FindOrderedHashTableEntryForBigIntKey_OrderedHashSet(
            this,
            table,
            <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_BigInt(&mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base_CodeAssembler,
                TypedCodeAssemblerVariable::<JSAny>::value(key),
                rt::EMPTY.as_ptr(),
            )),
            result,
            if_entry_found,
            if_not_found,
        );
    }
}

impl Generate {
    pub unsafe fn FindOrderedHashMapEntry(state: *mut CodeAssemblerState) {
        rt::local!(assembler, FindOrderedHashMapEntryAssembler);
        FindOrderedHashMapEntryAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"FindOrderedHashMapEntry".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2638,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::FindOrderedHashMapEntry);
        FindOrderedHashMapEntryAssembler::GenerateFindOrderedHashMapEntryImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashMapEntryAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashMapEntryAssembler_vtable {
    pub destroy: unsafe fn(*mut FindOrderedHashMapEntryAssembler),
    pub delete: unsafe fn(*mut FindOrderedHashMapEntryAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut FindOrderedHashMapEntryAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut FindOrderedHashMapEntryAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut FindOrderedHashMapEntryAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for FindOrderedHashMapEntryAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FindOrderedHashMapEntryAssembler) { FindOrderedHashMapEntryAssembler::dtor(this) }
}

pub static FindOrderedHashMapEntryAssembler_VTABLE: rt::Const<(rt::VTable<FindOrderedHashMapEntryAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FindOrderedHashMapEntryAssembler_vtable {
            destroy: FindOrderedHashMapEntryAssembler::dtor,
            delete: |p0| unsafe {
                FindOrderedHashMapEntryAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl FindOrderedHashMapEntryAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const FindOrderedHashMapEntryAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn GenerateFindOrderedHashMapEntryImpl(this: *mut Self) {
        let table = Self::Parameter_OrderedHashMap(
            this,
            FindOrderedHashMapEntryDescriptor::kTable,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f381a.p() }),
        );
        let original_key = Self::Parameter_JSAny(
            this,
            FindOrderedHashMapEntryDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dcafa.p() }),
        );
        rt::local!(key, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor_T::<{ PhiMachineRepresentationOf_JSAny }>(
            key,
            original_key,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _key = rt::guard(key);
        rt::local!(entry_start_position, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            entry_start_position,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base.base_CodeAssembler, 0),
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _entry_start_position = rt::guard(entry_start_position);
        rt::local!(entry_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            entry_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _entry_found = rt::guard(entry_found);
        rt::local!(not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            not_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_found = rt::guard(not_found);
        CollectionsBuiltinsAssembler::TryLookupOrderedHashTableIndex_OrderedHashMap(
            this as *mut CollectionsBuiltinsAssembler,
            table,
            key,
            entry_start_position,
            entry_found,
            not_found,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, entry_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(
                &raw mut (*this).base.base.base,
                TypedCodeAssemblerVariable::<IntPtrT>::value(entry_start_position),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, not_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                -1,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_OrderedHashMap(
        this: *mut Self,
        index: FindOrderedHashMapEntryDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<OrderedHashMap> {
        CodeAssembler::Parameter_OrderedHashMap(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: FindOrderedHashMapEntryDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn FindOrderedHashSetEntry(state: *mut CodeAssemblerState) {
        rt::local!(assembler, FindOrderedHashSetEntryAssembler);
        FindOrderedHashSetEntryAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"FindOrderedHashSetEntry".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2656,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::FindOrderedHashSetEntry);
        FindOrderedHashSetEntryAssembler::GenerateFindOrderedHashSetEntryImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashSetEntryAssembler {
    pub base: CollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindOrderedHashSetEntryAssembler_vtable {
    pub destroy: unsafe fn(*mut FindOrderedHashSetEntryAssembler),
    pub delete: unsafe fn(*mut FindOrderedHashSetEntryAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut FindOrderedHashSetEntryAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut FindOrderedHashSetEntryAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut FindOrderedHashSetEntryAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for FindOrderedHashSetEntryAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FindOrderedHashSetEntryAssembler) { FindOrderedHashSetEntryAssembler::dtor(this) }
}

pub static FindOrderedHashSetEntryAssembler_VTABLE: rt::Const<(rt::VTable<FindOrderedHashSetEntryAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FindOrderedHashSetEntryAssembler_vtable {
            destroy: FindOrderedHashSetEntryAssembler::dtor,
            delete: |p0| unsafe {
                FindOrderedHashSetEntryAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut CollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl FindOrderedHashSetEntryAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CollectionsBuiltinsAssembler::ctor(this as *mut CollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const FindOrderedHashSetEntryAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn GenerateFindOrderedHashSetEntryImpl(this: *mut Self) {
        let table = Self::Parameter_OrderedHashSet(
            this,
            FindOrderedHashSetEntryDescriptor::kTable,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a383f.p() }),
        );
        let original_key = Self::Parameter_JSAny(
            this,
            FindOrderedHashSetEntryDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9b6a5.p() }),
        );
        rt::local!(key, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor_T::<{ PhiMachineRepresentationOf_JSAny }>(
            key,
            original_key,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _key = rt::guard(key);
        rt::local!(entry_start_position, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            entry_start_position,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base.base_CodeAssembler, 0),
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _entry_start_position = rt::guard(entry_start_position);
        rt::local!(entry_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            entry_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _entry_found = rt::guard(entry_found);
        rt::local!(not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            not_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _not_found = rt::guard(not_found);
        CollectionsBuiltinsAssembler::TryLookupOrderedHashTableIndex_OrderedHashSet(
            this as *mut CollectionsBuiltinsAssembler,
            table,
            key,
            entry_start_position,
            entry_found,
            not_found,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, entry_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(
                &raw mut (*this).base.base.base,
                TypedCodeAssemblerVariable::<IntPtrT>::value(entry_start_position),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, not_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                -1,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_OrderedHashSet(
        this: *mut Self,
        index: FindOrderedHashSetEntryDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<OrderedHashSet> {
        CodeAssembler::Parameter_OrderedHashSet(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: FindOrderedHashSetEntryDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CollectionsBuiltinsAssembler::dtor(this as *mut CollectionsBuiltinsAssembler);
    }
}

impl CollectionsBuiltinsAssembler {
    /// Adds {value} to a FixedArray keyed by {key} in {groups}.
    ///
    /// Utility used by Object.groupBy and Map.groupBy.
    pub unsafe fn AddValueToKeyedGroup(
        this: *mut Self,
        context: TNode<Context>,
        groups: TNode<OrderedHashMap>,
        original_key: TNode<JSAny>,
        value: TNode<Object>,
        methodName: TNode<String_>,
    ) -> TNode<OrderedHashMap> {
        rt::local!(key, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor_T::<{ PhiMachineRepresentationOf_JSAny }>(
            key,
            original_key,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _key = rt::guard(key);
        rt::local!(grow, __Cr_function_7c2b3<TNode<OrderedHashMap>>);
        __Cr_function_7c2b3::<TNode<OrderedHashMap>>::__Cr_ctor_Lambda_void_Lambda_647_9e4bc(
            grow,
            CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2680 {
                this_: this,
                context: &raw const context,
                groups: &raw const groups,
                methodName: &raw const methodName,
            },
        );
        let _grow = rt::guard(grow);
        rt::local!(store_at_new_entry, __Cr_function_fn_38493);
        __Cr_function_fn_38493::__Cr_ctor_Lambda_void_Lambda_647_dc992(
            store_at_new_entry,
            CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2699 { this_: this, key, value },
        );
        let _store_at_new_entry = rt::guard(store_at_new_entry);
        rt::local!(store_at_existing_entry, __Cr_function_fn_38493);
        __Cr_function_fn_38493::__Cr_ctor_Lambda_void_Lambda_647_9a51f(
            store_at_existing_entry,
            CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2709 { this_: this, key, value },
        );
        let _store_at_existing_entry = rt::guard(store_at_existing_entry);
        Self::AddToOrderedHashTable_OrderedHashMap(this, groups, key, grow, store_at_new_entry, store_at_existing_entry)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2680 {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub context: *const TNode<Context>,
    pub groups: *const TNode<OrderedHashMap>,
    pub methodName: *const TNode<String_>,
}

impl CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2680 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<OrderedHashMap> {
        let new_groups =
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_OrderedHashMap(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_1410::<OrderedHashMap, String_, Object>(
                    &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                    Runtime::kOrderedHashMapGrow,
                    TNode::<Object>::new_T::<Context>(*(*this).context),
                    *(*this).groups,
                    *(*this).methodName,
                ),
                rt::EMPTY.as_ptr(),
            ));
        // The groups OrderedHashMap is not escaped to user script while grouping
        // items, so there can't be live iterators. So we don't need to keep the
        // pointer from the old table to the new one.
        rt::local!(did_grow, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            did_grow,
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _did_grow = rt::guard(did_grow);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            done,
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(done);
        CodeAssembler::Branch_TNode_IntegralT(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*(*this).this_).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<OrderedHashMap>(*(*this).groups),
                TNode::<Union_Smi_Object_aab6>::new_T::<OrderedHashMap>(new_groups),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_032a2.p() }),
            )),
            done,
            did_grow,
            branch_hint::kNone,
        );
        CodeStubAssembler::Bind(&raw mut (*(*this).this_).base.base, did_grow);
        CodeStubAssembler::StoreObjectFieldNoWriteBarrier::<
            Smi,
            { internal_MachineRepresentationOf_01265::<Smi>::value },
        >(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::new_T::<OrderedHashMap>(*(*this).groups),
            OrderedHashTable::<OrderedHashMap, 2>::NextTableOffset::<{ OrderedHashMap::kPrefixSize }>(),
            CodeAssembler::SmiConstant(&raw mut (*(*this).this_).base.base.base_CodeAssembler, 0),
        );
        CodeAssembler::Goto(&raw mut (*(*this).this_).base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*(*this).this_).base.base, done);
        new_groups
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2699 {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key: *mut TypedCodeAssemblerVariable<JSAny>,
    pub value: TNode<Object>,
}

impl CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2699 {
    #[inline]
    pub unsafe fn call(this: *const Self, table: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        let array = CodeStubAssembler::AllocateArrayList(
            &raw mut (*(*this).this_).base.base,
            CodeAssembler::Uint32Constant(&raw mut (*(*this).this_).base.base.base_CodeAssembler, 1),
        );
        CodeStubAssembler::ArrayListSet(
            &raw mut (*(*this).this_).base.base,
            array,
            CodeAssembler::Uint32Constant(&raw mut (*(*this).this_).base.base.base_CodeAssembler, 0),
            (*this).value,
        );
        CodeStubAssembler::ArrayListSetLength(
            &raw mut (*(*this).this_).base.base,
            array,
            CodeAssembler::Uint32Constant(&raw mut (*(*this).this_).base.base.base_CodeAssembler, 1),
        );
        CollectionsBuiltinsAssembler::StoreKeyValueInOrderedHashMapEntry(
            (*this).this_,
            table,
            TNode::<Object>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value((*this).key)),
            TNode::<Object>::new_T::<ArrayList>(array),
            entry_start,
            check_bounds::kAlways,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2709 {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key: *mut TypedCodeAssemblerVariable<JSAny>,
    pub value: TNode<Object>,
}

impl CollectionsBuiltinsAssembler_AddValueToKeyedGroup_Lambda_2709 {
    #[inline]
    pub unsafe fn call(this: *const Self, table: TNode<OrderedHashMap>, entry_start: TNode<IntPtrT>) {
        let array = <CodeAssembler_CheckedNode<Union_Smi_HeapNumber_bc61, true>>::to_TNode_ArrayList(
            &mut CodeAssembler::Cast_T::<Union_Smi_HeapNumber_bc61>(
                &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                CollectionsBuiltinsAssembler::LoadValueFromOrderedHashMapEntry(
                    (*this).this_,
                    table,
                    entry_start,
                    check_bounds::kAlways,
                ),
                rt::EMPTY.as_ptr(),
            ),
        );
        let new_array = CodeStubAssembler::ArrayListAdd(&raw mut (*(*this).this_).base.base, array, (*this).value);
        CollectionsBuiltinsAssembler::StoreKeyValueInOrderedHashMapEntry(
            (*this).this_,
            table,
            TNode::<Object>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value((*this).key)),
            TNode::<Object>::new_T::<ArrayList>(new_array),
            entry_start,
            check_bounds::kAlways,
        );
    }
}

impl WeakCollectionsBuiltinsAssembler {
    pub unsafe fn AddEntry(
        this: *mut Self,
        table: TNode<EphemeronHashTable>,
        key_index: TNode<IntPtrT>,
        key: TNode<Object>,
        value: TNode<Object>,
        number_of_elements: TNode<Int32T>,
    ) {
        // See EphemeronHashTable::AddEntry().
        let value_index = Self::ValueIndexFromKeyIndex(this, key_index);
        CodeStubAssembler::UnsafeStoreFixedArrayElement_TNode_FixedArray_TNode_IntPtrT_TNode_Object_Wri(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::new_T::<EphemeronHashTable>(table),
            key_index,
            key,
            UPDATE_EPHEMERON_KEY_WRITE_BARRIER,
            0,
        );
        CodeStubAssembler::UnsafeStoreFixedArrayElement_TNode_FixedArray_TNode_IntPtrT_TNode_Object_Wri(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::new_T::<EphemeronHashTable>(table),
            value_index,
            value,
            UPDATE_WRITE_BARRIER,
            0,
        );
        // See HashTableBase::ElementAdded().
        CodeStubAssembler::UnsafeStoreFixedArrayElement(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::new_T::<EphemeronHashTable>(table),
            HashTableBase::kNumberOfElementsIndex,
            CodeStubAssembler::SmiFromInt32(&raw mut (*this).base.base, number_of_elements),
        );
    }

    pub unsafe fn GetHash(
        this: *mut Self,
        key: TNode<HeapObject>,
        if_no_hash: *mut CodeAssemblerLabel,
    ) -> TNode<IntPtrT> {
        rt::local!(var_hash, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_hash,
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_hash = rt::guard(var_hash);
        rt::local!(if_symbol, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_symbol,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_symbol = rt::guard(if_symbol);
        rt::local!(return_result, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_result,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_result = rt::guard(return_result);
        CodeAssembler::GotoIfNot(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsJSReceiver(&raw mut (*this).base.base, key)),
            if_symbol,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            var_hash,
            CodeAssembler::Signed(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(CodeStubAssembler::LoadJSReceiverIdentityHash(
                        &raw mut (*this).base.base,
                        <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_JSReceiver(
                            &mut CodeAssembler::Cast_T::<HeapObject>(
                                &raw mut (*this).base.base.base_CodeAssembler,
                                key,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                        if_no_hash,
                    )),
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, return_result);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_symbol);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            var_hash,
            CodeAssembler::Signed(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<UintPtrT>(CodeAssembler::ChangeUint32ToWord(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Uint32T>(CodeStubAssembler::LoadNameHashAssumeComputed(
                        &raw mut (*this).base.base,
                        <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_Name(&mut CodeAssembler::Cast_T::<
                            HeapObject,
                        >(
                            &raw mut (*this).base.base.base_CodeAssembler,
                            key,
                            rt::EMPTY.as_ptr(),
                        )),
                    )),
                )),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, return_result);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, return_result);
        TypedCodeAssemblerVariable::<IntPtrT>::value(var_hash)
    }

    pub unsafe fn AllocateTable(
        this: *mut Self,
        variant: BaseCollectionsAssembler_Variant,
        at_least_space_for: TNode<IntPtrT>,
    ) -> TNode<HeapObject> {
        // See HashTable::New().
        let capacity = CodeStubAssembler::HashTableComputeCapacity(&raw mut (*this).base.base, at_least_space_for);
        // See HashTable::NewInternal().
        let length = Self::KeyIndexFromEntry(this, capacity);
        let table =
            <CodeAssembler_CheckedNode<FixedArrayBase, true>>::to_TNode_FixedArray(&mut CodeAssembler::Cast_T::<
                FixedArrayBase,
            >(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::AllocateFixedArray_IntPtrT(
                    &raw mut (*this).base.base,
                    HOLEY_ELEMENTS,
                    length,
                    <Flags<u8>>::base_new_T_a7beb(code_stub_assembler_allocation_flag::kNone),
                    __Cr_optional_15d95::<TNode<Map>>::__Cr_new_nullopt_t_7c9c5(nullopt),
                ),
                rt::EMPTY.as_ptr(),
            ));
        let map = CodeAssembler::HeapConstantNoHole::<Map>(
            &raw mut (*this).base.base.base_CodeAssembler,
            EphemeronHashTable::GetMap(Isolate::roots_table(CodeAssembler::isolate(
                &raw const (*this).base.base.base_CodeAssembler,
            ))),
        );
        CodeStubAssembler::StoreMapNoWriteBarrier_TNode_Map(
            &raw mut (*this).base.base,
            TNode::<HeapObject>::new_T::<FixedArray>(table),
            map,
        );
        CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
            &raw mut (*this).base.base,
            table,
            HashTableBase::kNumberOfElementsIndex,
            TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0)),
            SKIP_WRITE_BARRIER,
            check_bounds::kAlways,
        );
        CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
            &raw mut (*this).base.base,
            table,
            HashTableBase::kNumberOfDeletedElementsIndex,
            TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(&raw mut (*this).base.base.base_CodeAssembler, 0)),
            SKIP_WRITE_BARRIER,
            check_bounds::kAlways,
        );
        CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
            &raw mut (*this).base.base,
            table,
            HashTableBase::kCapacityIndex,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromIntPtr(&raw mut (*this).base.base, capacity)),
            SKIP_WRITE_BARRIER,
            check_bounds::kAlways,
        );
        let start = Self::KeyIndexFromEntry(
            this,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
        );
        CodeStubAssembler::FillFixedArrayWithValue_IntPtrT(
            &raw mut (*this).base.base,
            HOLEY_ELEMENTS,
            table,
            start,
            length,
            root_index::kUndefinedValue,
        );
        TNode::<HeapObject>::new_T::<FixedArray>(table)
    }

    /// Generates and sets the identity for a JSRececiver.
    pub unsafe fn CreateIdentityHash(this: *mut Self, key: TNode<Object>) -> TNode<Smi> {
        let function_addr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base.base_CodeAssembler,
            ExternalReference::jsreceiver_create_identity_hash(),
        );
        let isolate_ptr = CodeAssembler::ExternalConstant(
            &raw mut (*this).base.base.base_CodeAssembler,
            ExternalReference::isolate_address(),
        );
        let type_ptr = MachineType::Pointer();
        let type_tagged = MachineType::AnyTagged();
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_Smi(&mut CodeAssembler::Cast(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallCFunction_Node_ptr_optional_MachineType_T_T_1647::<ExternalReference, Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                function_addr.to_Node_ptr(),
                __Cr_optional_15d95::<MachineType>::__Cr_new_T_389_124fd(type_tagged),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<ExternalReference>>(type_ptr, isolate_ptr),
                __Cr_make_pair_T_T_525_9be21::<MachineType, TNode<Object>>(type_tagged, key),
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn EntryMask(this: *mut Self, capacity: TNode<IntPtrT>) -> TNode<IntPtrT> {
        CodeAssembler::IntPtrSub_TNode_IntPtrT(
            &raw mut (*this).base.base.base_CodeAssembler,
            capacity,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
        )
    }

    pub unsafe fn Coefficient(this: *mut Self, capacity: TNode<IntPtrT>) -> TNode<IntPtrT> {
        const { assert!(EphemeronHashTableShape::kDoHashSpreading) };
        rt::local!(coeff, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            coeff,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 1),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _coeff = rt::guard(coeff);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_CodeAssemblerVariable_ptr(
            done,
            &raw mut (*this).base.base.base_CodeAssembler,
            coeff as *mut CodeAssemblerVariable,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _done = rt::guard(done);
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::IntPtrLessThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(capacity),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    1i32.wrapping_shl(*EphemeronHashTableShape_kHashBits.p()) as isize,
                )),
            )),
            done,
            goto_hint::kNone,
        );
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            coeff,
            CodeAssembler::Signed(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::WordShr_TNode_IntegralT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TNode::<WordT>::new_T::<IntPtrT>(capacity),
                    TNode::<IntegralT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                        &raw mut (*this).base.base.base_CodeAssembler,
                        *EphemeronHashTableShape_kHashBits.p() as isize,
                    )),
                ),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, done);
        TypedCodeAssemblerVariable::<IntPtrT>::value(coeff)
    }

    pub unsafe fn FindKeyIndex(
        this: *mut Self,
        table: TNode<HeapObject>,
        key_hash: TNode<IntPtrT>,
        capacity: TNode<IntPtrT>,
        key_compare: *const __Cr_function_fn_b90d2,
    ) -> TNode<IntPtrT> {
        // See HashTable::FirstProbe().
        let entry_mask = Self::EntryMask(this, capacity);
        rt::local!(var_entry, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_entry,
            CodeAssembler::WordAnd_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::IntPtrMul_TNode_IntPtrT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    key_hash,
                    Self::Coefficient(this, capacity),
                ),
                entry_mask,
            ),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_entry = rt::guard(var_entry);
        rt::local!(var_count, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_count,
            CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, 0),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_count = rt::guard(var_count);
        rt::local!(loop_, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor_initializer_list_CodeAssemblerVariable_ptr(
            loop_,
            &raw mut (*this).base.base.base_CodeAssembler,
            initializer_list::<*mut CodeAssemblerVariable> {
                __begin_: &[var_count as *mut CodeAssemblerVariable, var_entry as *mut CodeAssemblerVariable]
                    as *const [*mut CodeAssemblerVariable; 2]
                    as *const *mut CodeAssemblerVariable,
                __size_: 2,
            },
            CodeAssemblerLabel::kNonDeferred,
        );
        let _loop = rt::guard(loop_);
        rt::local!(if_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_found,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_found = rt::guard(if_found);
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, loop_);
        let key_index = Self::KeyIndexFromEntry(this, TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry));
        let entry_key = CodeStubAssembler::UnsafeLoadFixedArrayElement_TNode_IntPtrT(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_FixedArray(
                &mut CodeAssembler::Cast_T::<HeapObject>(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    table,
                    rt::EMPTY.as_ptr(),
                ),
            ),
            key_index,
            0,
        );
        __Cr_function_fn_b90d2::__Cr_call_T_T_const_383b1(key_compare, entry_key, if_found);
        // See HashTable::NextProbe().
        CodeStubAssembler::Increment_IntPtrT(&raw mut (*this).base.base, var_count, 1);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            var_entry,
            CodeAssembler::WordAnd_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeAssembler::IntPtrAdd_TNode_IntPtrT(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_entry),
                    TypedCodeAssemblerVariable::<IntPtrT>::value(var_count),
                ),
                entry_mask,
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, loop_);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_found);
        key_index
    }

    /// Builds code that finds an EphemeronHashTable entry available for a new
    /// entry.
    pub unsafe fn FindKeyIndexForInsertion(
        this: *mut Self,
        table: TNode<HeapObject>,
        key_hash: TNode<IntPtrT>,
        capacity: TNode<IntPtrT>,
    ) -> TNode<IntPtrT> {
        // See HashTable::FindInsertionEntry().
        let is_not_live = WeakCollectionsBuiltinsAssembler_FindKeyIndexForInsertion_Lambda { this_: this };
        {
            rt::temp!(t_1, __Cr_function_fn_b90d2);
            __Cr_function_fn_b90d2::__Cr_ctor_Lambda_void_Lambda_647_6dc51(t_1.p(), is_not_live);
            Self::FindKeyIndex(this, table, key_hash, capacity, t_1.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionsBuiltinsAssembler_FindKeyIndexForInsertion_Lambda {
    /// This is the negative form of BaseShape::IsLive().
    pub this_: *mut WeakCollectionsBuiltinsAssembler,
}

impl WeakCollectionsBuiltinsAssembler_FindKeyIndexForInsertion_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, entry_key: TNode<Object>, if_found: *mut CodeAssemblerLabel) {
        // This is the negative form of BaseShape::IsLive().
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeAssembler::Word32Or(
                &raw mut (*(*this).this_).base.base.base_CodeAssembler,
                CodeStubAssembler::IsTheHole(
                    &raw mut (*(*this).this_).base.base,
                    entry_key,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ae7cd.p() }),
                ),
                CodeStubAssembler::IsUndefined(
                    &raw mut (*(*this).this_).base.base,
                    entry_key,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_869c1.p() }),
                ),
            )),
            if_found,
            goto_hint::kNone,
        );
    }
}

impl WeakCollectionsBuiltinsAssembler {
    /// Builds code that finds the EphemeronHashTable entry with key that matches
    /// {key} and returns the entry's key index. If {key} cannot be found, jumps to
    /// {if_not_found}.
    pub unsafe fn FindKeyIndexForKey(
        this: *mut Self,
        table: TNode<HeapObject>,
        mut key: TNode<Object>,
        hash: TNode<IntPtrT>,
        capacity: TNode<IntPtrT>,
        mut if_not_found: *mut CodeAssemblerLabel,
    ) -> TNode<IntPtrT> {
        // See HashTable::FindEntry().
        let match_key_or_exit_on_empty = WeakCollectionsBuiltinsAssembler_FindKeyIndexForKey_Lambda {
            this_: this,
            if_not_found: &raw mut if_not_found,
            key: &raw mut key,
        };
        {
            rt::temp!(t_1, __Cr_function_fn_b90d2);
            __Cr_function_fn_b90d2::__Cr_ctor_Lambda_void_Lambda_647_de09d(t_1.p(), match_key_or_exit_on_empty);
            Self::FindKeyIndex(this, table, hash, capacity, t_1.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionsBuiltinsAssembler_FindKeyIndexForKey_Lambda {
    pub this_: *mut WeakCollectionsBuiltinsAssembler,
    pub if_not_found: *mut *mut CodeAssemblerLabel,
    pub key: *mut TNode<Object>,
}

impl WeakCollectionsBuiltinsAssembler_FindKeyIndexForKey_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, entry_key: TNode<Object>, if_same: *mut CodeAssemblerLabel) {
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::IsUndefined(
                &raw mut (*(*this).this_).base.base,
                entry_key,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dddf6.p() }),
            )),
            *(*this).if_not_found,
            goto_hint::kNone,
        );
        CodeAssembler::GotoIf(
            &raw mut (*(*this).this_).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*(*this).this_).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(entry_key),
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(*(*this).key),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_71c53.p() }),
            )),
            if_same,
            goto_hint::kNone,
        );
    }
}

impl WeakCollectionsBuiltinsAssembler {
    pub unsafe fn KeyIndexFromEntry(this: *mut Self, entry: TNode<IntPtrT>) -> TNode<IntPtrT> {
        // See HashTable::KeyAt().
        // (entry * kEntrySize) + kElementsStartIndex + kEntryKeyIndex
        CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::IntPtrMul_TNode_IntPtrT(
                &raw mut (*this).base.base.base_CodeAssembler,
                entry,
                CodeAssembler::IntPtrConstant(&raw mut (*this).base.base.base_CodeAssembler, kEntrySize as isize),
            ),
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                (kElementsStartIndex + kEntryKeyIndex) as isize,
            ),
        )
    }

    pub unsafe fn LoadNumberOfElements(
        this: *mut Self,
        table: TNode<EphemeronHashTable>,
        offset: i32,
    ) -> TNode<Int32T> {
        let number_of_elements = CodeStubAssembler::SmiToInt32(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::UnsafeLoadFixedArrayElement(
                    &raw mut (*this).base.base,
                    TNode::<FixedArray>::new_T::<EphemeronHashTable>(table),
                    HashTableBase::kNumberOfElementsIndex,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Int32Add(
            &raw mut (*this).base.base.base_CodeAssembler,
            number_of_elements,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, offset),
        )
    }

    pub unsafe fn LoadNumberOfDeleted(this: *mut Self, table: TNode<EphemeronHashTable>, offset: i32) -> TNode<Int32T> {
        let number_of_deleted = CodeStubAssembler::SmiToInt32(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::UnsafeLoadFixedArrayElement(
                    &raw mut (*this).base.base,
                    TNode::<FixedArray>::new_T::<EphemeronHashTable>(table),
                    HashTableBase::kNumberOfDeletedElementsIndex,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
        CodeAssembler::Int32Add(
            &raw mut (*this).base.base.base_CodeAssembler,
            number_of_deleted,
            CodeAssembler::Int32Constant(&raw mut (*this).base.base.base_CodeAssembler, offset),
        )
    }

    pub unsafe fn LoadTable(this: *mut Self, collection: TNode<JSWeakCollection>) -> TNode<EphemeronHashTable> {
        <CodeAssembler_CheckedNode<Object, true>>::to_TNode_EphemeronHashTable(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeStubAssembler::LoadObjectField(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::new_T::<JSWeakCollection>(collection),
                offset_of!(JSWeakCollection, table_) as i32,
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    pub unsafe fn LoadTableCapacity(this: *mut Self, table: TNode<EphemeronHashTable>) -> TNode<IntPtrT> {
        CodeStubAssembler::PositiveSmiUntag(
            &raw mut (*this).base.base,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                CodeStubAssembler::UnsafeLoadFixedArrayElement(
                    &raw mut (*this).base.base,
                    TNode::<FixedArray>::new_T::<EphemeronHashTable>(table),
                    HashTableBase::kCapacityIndex,
                    0,
                ),
                rt::EMPTY.as_ptr(),
            )),
        )
    }

    pub unsafe fn InsufficientCapacityToAdd(
        this: *mut Self,
        capacity: TNode<Int32T>,
        number_of_elements: TNode<Int32T>,
        number_of_deleted: TNode<Int32T>,
    ) -> TNode<Word32T> {
        // This is the negative form of HashTable::HasSufficientCapacityToAdd().
        // Return true if:
        //   - more than 50% of the available space are deleted elements
        //   - less than 50% will be available
        let available =
            CodeAssembler::Int32Sub(&raw mut (*this).base.base.base_CodeAssembler, capacity, number_of_elements);
        let half_available = CodeAssembler::Signed_TNode_Word32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::Word32Shr(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(available),
                1,
            ),
        );
        let needed_available = CodeAssembler::Signed_TNode_Word32T(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::Word32Shr(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(number_of_elements),
                1,
            ),
        );
        // deleted > half
        // elements + needed available > capacity
        TNode::<Word32T>::new_T::<BoolT>(CodeAssembler::Word32Or(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::Int32GreaterThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(number_of_deleted),
                TNode::<Word32T>::new_T::<Int32T>(half_available),
            ),
            CodeAssembler::Int32GreaterThan(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Add(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    number_of_elements,
                    needed_available,
                )),
                TNode::<Word32T>::new_T::<Int32T>(capacity),
            ),
        ))
    }

    pub unsafe fn RemoveEntry(
        this: *mut Self,
        table: TNode<EphemeronHashTable>,
        key_index: TNode<IntPtrT>,
        number_of_elements: TNode<IntPtrT>,
    ) {
        // See EphemeronHashTable::RemoveEntry().
        let value_index = Self::ValueIndexFromKeyIndex(this, key_index);
        CodeStubAssembler::StoreFixedArrayElement_IntPtrT_TNode_Object(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::new_T::<EphemeronHashTable>(table),
            key_index,
            TNode::<Object>::new_T::<ReadOnly<TheHole>>(CodeStubAssembler::TheHoleConstant(&raw mut (*this).base.base)),
            UPDATE_WRITE_BARRIER,
            0,
            check_bounds::kAlways,
        );
        CodeStubAssembler::StoreFixedArrayElement_IntPtrT_TNode_Object(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::new_T::<EphemeronHashTable>(table),
            value_index,
            TNode::<Object>::new_T::<ReadOnly<TheHole>>(CodeStubAssembler::TheHoleConstant(&raw mut (*this).base.base)),
            UPDATE_WRITE_BARRIER,
            0,
            check_bounds::kAlways,
        );
        // See HashTableBase::ElementRemoved().
        let number_of_deleted = Self::LoadNumberOfDeleted(this, table, 1);
        CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::new_T::<EphemeronHashTable>(table),
            HashTableBase::kNumberOfElementsIndex,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromIntPtr(
                &raw mut (*this).base.base,
                number_of_elements,
            )),
            SKIP_WRITE_BARRIER,
            check_bounds::kAlways,
        );
        CodeStubAssembler::StoreFixedArrayElement_TNode_Object(
            &raw mut (*this).base.base,
            TNode::<FixedArray>::new_T::<EphemeronHashTable>(table),
            HashTableBase::kNumberOfDeletedElementsIndex,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiFromInt32(
                &raw mut (*this).base.base,
                number_of_deleted,
            )),
            SKIP_WRITE_BARRIER,
            check_bounds::kAlways,
        );
    }

    pub unsafe fn ShouldRehash(
        this: *mut Self,
        number_of_elements: TNode<Int32T>,
        number_of_deleted: TNode<Int32T>,
    ) -> TNode<BoolT> {
        // Rehash if more than 33% of the entries are deleted.
        CodeAssembler::Int32GreaterThanOrEqual(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Word32Shl(
                &raw mut (*this).base.base.base_CodeAssembler,
                number_of_deleted,
                1,
            )),
            TNode::<Word32T>::new_T::<Int32T>(number_of_elements),
        )
    }

    pub unsafe fn ShouldShrink(
        this: *mut Self,
        capacity: TNode<IntPtrT>,
        number_of_elements: TNode<IntPtrT>,
    ) -> TNode<Word32T> {
        // See HashTable::Shrink().
        let quarter_capacity =
            CodeAssembler::WordShr_TNode_IntPtrT(&raw mut (*this).base.base.base_CodeAssembler, capacity, 2);
        // Shrink to fit the number of elements if only a quarter of the
        // capacity is filled with elements.
        // Allocate a new dictionary with room for at least the current
        // number of elements. The allocation method will make sure that
        // there is extra room in the dictionary for additions. Don't go
        // lower than room for 16 elements.
        TNode::<Word32T>::new_T::<BoolT>(CodeAssembler::Word32And_TNode_BoolT(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::IntPtrLessThanOrEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(number_of_elements),
                TNode::<WordT>::new_T::<IntPtrT>(quarter_capacity),
            ),
            CodeAssembler::IntPtrGreaterThanOrEqual(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<WordT>::new_T::<IntPtrT>(number_of_elements),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    16,
                )),
            ),
        ))
    }

    pub unsafe fn ValueIndexFromKeyIndex(this: *mut Self, key_index: TNode<IntPtrT>) -> TNode<IntPtrT> {
        CodeAssembler::IntPtrAdd_TNode_IntPtrT(
            &raw mut (*this).base.base.base_CodeAssembler,
            key_index,
            CodeAssembler::IntPtrConstant(
                &raw mut (*this).base.base.base_CodeAssembler,
                (ObjectHashTableShapeBase::kEntryValueIndex - kEntryKeyIndex) as isize,
            ),
        )
    }
}

impl Generate {
    pub unsafe fn WeakMapConstructor(state: *mut CodeAssemblerState) {
        rt::local!(assembler, WeakMapConstructorAssembler);
        WeakMapConstructorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WeakMapConstructor".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2978,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::WeakMapConstructor);
        WeakMapConstructorAssembler::GenerateWeakMapConstructorImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapConstructorAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapConstructorAssembler_vtable {
    pub destroy: unsafe fn(*mut WeakMapConstructorAssembler),
    pub delete: unsafe fn(*mut WeakMapConstructorAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut WeakMapConstructorAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut WeakMapConstructorAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut WeakMapConstructorAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for WeakMapConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakMapConstructorAssembler) { WeakMapConstructorAssembler::dtor(this) }
}

pub static WeakMapConstructorAssembler_VTABLE: rt::Const<(rt::VTable<WeakMapConstructorAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapConstructorAssembler_vtable {
            destroy: WeakMapConstructorAssembler::dtor,
            delete: |p0| unsafe {
                WeakMapConstructorAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl WeakMapConstructorAssembler {
    pub unsafe fn GenerateWeakMapConstructorImpl(this: *mut Self) {
        let new_target = Self::Parameter_Object(
            this,
            Builtin_WeakMapConstructor_InterfaceDescriptor::kJSNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_be61f.p() }),
        );
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(Self::UncheckedParameter_Int32T(
                this,
                Builtin_WeakMapConstructor_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_WeakMapConstructor_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_64604.p() }),
        );
        BaseCollectionsAssembler::GenerateConstructor(
            &raw mut (*this).base.base,
            BaseCollectionsAssembler::kWeakMap,
            Handle::<String_>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_WeakMap_string_a0855(
                Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base.base.base_CodeAssembler))
                    as *mut FactoryBase<Factory>,
            )),
            new_target,
            argc,
            context,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_WeakMapConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_WeakMapConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_WeakMapConstructor_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::ctor(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WeakMapConstructorAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::dtor(this as *mut WeakCollectionsBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn WeakSetConstructor(state: *mut CodeAssemblerState) {
        rt::local!(assembler, WeakSetConstructorAssembler);
        WeakSetConstructorAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WeakSetConstructor".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2988,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::WeakSetConstructor);
        WeakSetConstructorAssembler::GenerateWeakSetConstructorImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetConstructorAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetConstructorAssembler_vtable {
    pub destroy: unsafe fn(*mut WeakSetConstructorAssembler),
    pub delete: unsafe fn(*mut WeakSetConstructorAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut WeakSetConstructorAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut WeakSetConstructorAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut WeakSetConstructorAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for WeakSetConstructorAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakSetConstructorAssembler) { WeakSetConstructorAssembler::dtor(this) }
}

pub static WeakSetConstructorAssembler_VTABLE: rt::Const<(rt::VTable<WeakSetConstructorAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakSetConstructorAssembler_vtable {
            destroy: WeakSetConstructorAssembler::dtor,
            delete: |p0| unsafe {
                WeakSetConstructorAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl WeakSetConstructorAssembler {
    pub unsafe fn GenerateWeakSetConstructorImpl(this: *mut Self) {
        let new_target = Self::Parameter_Object(
            this,
            Builtin_WeakSetConstructor_InterfaceDescriptor::kJSNewTarget,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_980fd.p() }),
        );
        let argc = CodeAssembler::ChangeInt32ToIntPtr(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(Self::UncheckedParameter_Int32T(
                this,
                Builtin_WeakSetConstructor_InterfaceDescriptor::kJSActualArgumentsCount,
            )),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_WeakSetConstructor_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dffd4.p() }),
        );
        BaseCollectionsAssembler::GenerateConstructor(
            &raw mut (*this).base.base,
            BaseCollectionsAssembler::kWeakSet,
            Handle::<String_>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_WeakSet_string_869ba(
                Isolate::factory(CodeAssembler::isolate(&raw const (*this).base.base.base.base_CodeAssembler))
                    as *mut FactoryBase<Factory>,
            )),
            new_target,
            argc,
            context,
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_WeakSetConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_WeakSetConstructor_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn UncheckedParameter_Int32T(
        this: *mut Self,
        index: Builtin_WeakSetConstructor_InterfaceDescriptor_ParameterIndices,
    ) -> TNode<Int32T> {
        CodeAssembler::UncheckedParameter::<Int32T>(&raw mut (*this).base.base.base.base_CodeAssembler, index)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::ctor(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WeakSetConstructorAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::dtor(this as *mut WeakCollectionsBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn WeakMapLookupHashIndex(state: *mut CodeAssemblerState) {
        rt::local!(assembler, WeakMapLookupHashIndexAssembler);
        WeakMapLookupHashIndexAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WeakMapLookupHashIndex".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            2998,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::WeakMapLookupHashIndex);
        WeakMapLookupHashIndexAssembler::GenerateWeakMapLookupHashIndexImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapLookupHashIndexAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapLookupHashIndexAssembler_vtable {
    pub destroy: unsafe fn(*mut WeakMapLookupHashIndexAssembler),
    pub delete: unsafe fn(*mut WeakMapLookupHashIndexAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut WeakMapLookupHashIndexAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut WeakMapLookupHashIndexAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut WeakMapLookupHashIndexAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for WeakMapLookupHashIndexAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakMapLookupHashIndexAssembler) { WeakMapLookupHashIndexAssembler::dtor(this) }
}

pub static WeakMapLookupHashIndexAssembler_VTABLE: rt::Const<(rt::VTable<WeakMapLookupHashIndexAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapLookupHashIndexAssembler_vtable {
            destroy: WeakMapLookupHashIndexAssembler::dtor,
            delete: |p0| unsafe {
                WeakMapLookupHashIndexAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl WeakMapLookupHashIndexAssembler {
    pub unsafe fn GenerateWeakMapLookupHashIndexImpl(this: *mut Self) {
        let table = Self::Parameter_EphemeronHashTable(
            this,
            WeakMapLookupHashIndexDescriptor::kTable,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a7396.p() }),
        );
        let key = Self::Parameter_Object(
            this,
            WeakMapLookupHashIndexDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a0636.p() }),
        );
        rt::local!(if_cannot_be_held_weakly, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_cannot_be_held_weakly,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_cannot_be_held_weakly = rt::guard(if_cannot_be_held_weakly);
        BaseCollectionsAssembler::GotoIfCannotBeHeldWeakly(&raw mut (*this).base.base, key, if_cannot_be_held_weakly);
        let hash = WeakCollectionsBuiltinsAssembler::GetHash(
            this as *mut WeakCollectionsBuiltinsAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                key,
                rt::EMPTY.as_ptr(),
            )),
            if_cannot_be_held_weakly,
        );
        let capacity =
            WeakCollectionsBuiltinsAssembler::LoadTableCapacity(this as *mut WeakCollectionsBuiltinsAssembler, table);
        let key_index = WeakCollectionsBuiltinsAssembler::FindKeyIndexForKey(
            this as *mut WeakCollectionsBuiltinsAssembler,
            TNode::<HeapObject>::new_T::<EphemeronHashTable>(table),
            key,
            hash,
            capacity,
            if_cannot_be_held_weakly,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeStubAssembler::SmiTag(
                &raw mut (*this).base.base.base,
                WeakCollectionsBuiltinsAssembler::ValueIndexFromKeyIndex(
                    this as *mut WeakCollectionsBuiltinsAssembler,
                    key_index,
                ),
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_cannot_be_held_weakly);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                -1,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_EphemeronHashTable(
        this: *mut Self,
        index: WeakMapLookupHashIndexDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<EphemeronHashTable> {
        CodeAssembler::Parameter_EphemeronHashTable(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: WeakMapLookupHashIndexDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::ctor(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WeakMapLookupHashIndexAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::dtor(this as *mut WeakCollectionsBuiltinsAssembler);
    }
}

impl WeakCollectionsBuiltinsAssembler {
    pub unsafe fn TableGetIfExists(
        this: *mut Self,
        context: TNode<Context>,
        receiver: TNode<JSWeakMap>,
        table: TNode<EphemeronHashTable>,
        key: TNode<JSAny>,
        if_found: *mut CodeAssemblerLabel,
        if_not_found: *mut CodeAssemblerLabel,
    ) -> TNode<JSAny> {
        let index = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_Smi(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<EphemeronHashTable, JSAny, Object>(
                &raw mut (*this).base.base.base_CodeAssembler,
                builtin::WeakMapLookupHashIndex,
                TNode::<Object>::new_T::<Context>(context),
                table,
                key,
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(index),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant(
                    &raw mut (*this).base.base.base_CodeAssembler,
                    -1,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_720db.p() }),
            )),
            if_not_found,
            goto_hint::kNone,
        );
        let res = <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeStubAssembler::LoadFixedArrayElement_IntPtrT(
                &raw mut (*this).base.base,
                TNode::<FixedArray>::new_T::<EphemeronHashTable>(table),
                CodeStubAssembler::SmiUntag(&raw mut (*this).base.base, index),
                0,
                check_bounds::kAlways,
            ),
            rt::EMPTY.as_ptr(),
        ));
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, if_found);
        res
    }
}

impl Generate {
    pub unsafe fn WeakMapPrototypeGet(state: *mut CodeAssemblerState) {
        rt::local!(assembler, WeakMapPrototypeGetAssembler);
        WeakMapPrototypeGetAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WeakMapPrototypeGet".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3031,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::WeakMapPrototypeGet);
        WeakMapPrototypeGetAssembler::GenerateWeakMapPrototypeGetImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeGetAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeGetAssembler_vtable {
    pub destroy: unsafe fn(*mut WeakMapPrototypeGetAssembler),
    pub delete: unsafe fn(*mut WeakMapPrototypeGetAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut WeakMapPrototypeGetAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut WeakMapPrototypeGetAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut WeakMapPrototypeGetAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for WeakMapPrototypeGetAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakMapPrototypeGetAssembler) { WeakMapPrototypeGetAssembler::dtor(this) }
}

pub static WeakMapPrototypeGetAssembler_VTABLE: rt::Const<(rt::VTable<WeakMapPrototypeGetAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapPrototypeGetAssembler_vtable {
            destroy: WeakMapPrototypeGetAssembler::dtor,
            delete: |p0| unsafe {
                WeakMapPrototypeGetAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl WeakMapPrototypeGetAssembler {
    pub unsafe fn GenerateWeakMapPrototypeGetImpl(this: *mut Self) {
        let orig_receiver = Self::Parameter_JSAny(
            this,
            Builtin_WeakMapPrototypeGet_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cde6e.p() }),
        );
        let key = Self::Parameter_JSAny(
            this,
            Builtin_WeakMapPrototypeGet_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_265b9.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_WeakMapPrototypeGet_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_094b1.p() }),
        );
        rt::local!(return_undefined, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_undefined,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_undefined = rt::guard(return_undefined);
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(orig_receiver),
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.get".as_ptr(),
        );
        let receiver = <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSWeakMap_JSWeakMap(
            &mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        rt::local!(if_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_found = rt::guard(if_found);
        rt::local!(if_not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_not_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_found = rt::guard(if_not_found);
        let res = TNode::<Object>::new_T::<JSAny>(WeakCollectionsBuiltinsAssembler::TableGetIfExists(
            this as *mut WeakCollectionsBuiltinsAssembler,
            context,
            receiver,
            WeakCollectionsBuiltinsAssembler::LoadTable(
                this as *mut WeakCollectionsBuiltinsAssembler,
                TNode::<JSWeakCollection>::new_T::<JSWeakMap>(receiver),
            ),
            key,
            if_found,
            if_not_found,
        ));
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_found);
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base.base_CodeAssembler, res);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_not_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                &raw mut (*this).base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_WeakMapPrototypeGet_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_WeakMapPrototypeGet_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::ctor(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WeakMapPrototypeGetAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::dtor(this as *mut WeakCollectionsBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn WeakMapPrototypeHas(state: *mut CodeAssemblerState) {
        rt::local!(assembler, WeakMapPrototypeHasAssembler);
        WeakMapPrototypeHasAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WeakMapPrototypeHas".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3053,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::WeakMapPrototypeHas);
        WeakMapPrototypeHasAssembler::GenerateWeakMapPrototypeHasImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeHasAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeHasAssembler_vtable {
    pub destroy: unsafe fn(*mut WeakMapPrototypeHasAssembler),
    pub delete: unsafe fn(*mut WeakMapPrototypeHasAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut WeakMapPrototypeHasAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut WeakMapPrototypeHasAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut WeakMapPrototypeHasAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for WeakMapPrototypeHasAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakMapPrototypeHasAssembler) { WeakMapPrototypeHasAssembler::dtor(this) }
}

pub static WeakMapPrototypeHasAssembler_VTABLE: rt::Const<(rt::VTable<WeakMapPrototypeHasAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapPrototypeHasAssembler_vtable {
            destroy: WeakMapPrototypeHasAssembler::dtor,
            delete: |p0| unsafe {
                WeakMapPrototypeHasAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl WeakMapPrototypeHasAssembler {
    pub unsafe fn GenerateWeakMapPrototypeHasImpl(this: *mut Self) {
        let orig_receiver = Self::Parameter_JSAny(
            this,
            Builtin_WeakMapPrototypeHas_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6c815.p() }),
        );
        let key = Self::Parameter_JSAny(
            this,
            Builtin_WeakMapPrototypeHas_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_10f3a.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_WeakMapPrototypeHas_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c66d3.p() }),
        );
        rt::local!(return_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_false,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_false = rt::guard(return_false);
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(orig_receiver),
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.has".as_ptr(),
        );
        let receiver = <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSWeakMap_JSWeakMap(
            &mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        let table = WeakCollectionsBuiltinsAssembler::LoadTable(
            this as *mut WeakCollectionsBuiltinsAssembler,
            TNode::<JSWeakCollection>::new_T::<JSWeakMap>(receiver),
        );
        let index = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<EphemeronHashTable, JSAny, Object>(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            builtin::WeakMapLookupHashIndex,
            TNode::<Object>::new_T::<Context>(context),
            table,
            key,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(index),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    -1,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6579c.p() }),
            )),
            return_false,
            goto_hint::kNone,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, return_false);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(
                &raw mut (*this).base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_WeakMapPrototypeHas_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_WeakMapPrototypeHas_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::ctor(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WeakMapPrototypeHasAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::dtor(this as *mut WeakCollectionsBuiltinsAssembler);
    }
}

impl Generate {
    /// Helper that removes the entry with a given key from the backing store
    /// (EphemeronHashTable) of a WeakMap or WeakSet.
    pub unsafe fn WeakCollectionDelete(state: *mut CodeAssemblerState) {
        // Helper that removes the entry with a given key from the backing store
        // (EphemeronHashTable) of a WeakMap or WeakSet.
        rt::local!(assembler, WeakCollectionDeleteAssembler);
        WeakCollectionDeleteAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WeakCollectionDelete".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3078,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::WeakCollectionDelete);
        WeakCollectionDeleteAssembler::GenerateWeakCollectionDeleteImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionDeleteAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionDeleteAssembler_vtable {
    pub destroy: unsafe fn(*mut WeakCollectionDeleteAssembler),
    pub delete: unsafe fn(*mut WeakCollectionDeleteAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut WeakCollectionDeleteAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut WeakCollectionDeleteAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut WeakCollectionDeleteAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for WeakCollectionDeleteAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakCollectionDeleteAssembler) { WeakCollectionDeleteAssembler::dtor(this) }
}

pub static WeakCollectionDeleteAssembler_VTABLE: rt::Const<(rt::VTable<WeakCollectionDeleteAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakCollectionDeleteAssembler_vtable {
            destroy: WeakCollectionDeleteAssembler::dtor,
            delete: |p0| unsafe {
                WeakCollectionDeleteAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl WeakCollectionDeleteAssembler {
    pub unsafe fn GenerateWeakCollectionDeleteImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            WeakCollectionDeleteDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_00d45.p() }),
        );
        let collection = Self::Parameter_JSWeakCollection(
            this,
            WeakCollectionDeleteDescriptor::kCollection,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_18286.p() }),
        );
        let key = Self::Parameter_Object(
            this,
            WeakCollectionDeleteDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f5aae.p() }),
        );
        rt::local!(call_runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            call_runtime,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_runtime = rt::guard(call_runtime);
        rt::local!(if_cannot_be_held_weakly, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_cannot_be_held_weakly,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_cannot_be_held_weakly = rt::guard(if_cannot_be_held_weakly);
        BaseCollectionsAssembler::GotoIfCannotBeHeldWeakly(&raw mut (*this).base.base, key, if_cannot_be_held_weakly);
        let hash = WeakCollectionsBuiltinsAssembler::GetHash(
            this as *mut WeakCollectionsBuiltinsAssembler,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                key,
                rt::EMPTY.as_ptr(),
            )),
            if_cannot_be_held_weakly,
        );
        let table =
            WeakCollectionsBuiltinsAssembler::LoadTable(this as *mut WeakCollectionsBuiltinsAssembler, collection);
        let capacity =
            WeakCollectionsBuiltinsAssembler::LoadTableCapacity(this as *mut WeakCollectionsBuiltinsAssembler, table);
        let key_index = WeakCollectionsBuiltinsAssembler::FindKeyIndexForKey(
            this as *mut WeakCollectionsBuiltinsAssembler,
            TNode::<HeapObject>::new_T::<EphemeronHashTable>(table),
            key,
            hash,
            capacity,
            if_cannot_be_held_weakly,
        );
        let number_of_elements = WeakCollectionsBuiltinsAssembler::LoadNumberOfElements(
            this as *mut WeakCollectionsBuiltinsAssembler,
            table,
            -1,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<Word32T>(WeakCollectionsBuiltinsAssembler::ShouldShrink(
                this as *mut WeakCollectionsBuiltinsAssembler,
                capacity,
                CodeAssembler::ChangeInt32ToIntPtr(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    TNode::<Word32T>::new_T::<Int32T>(number_of_elements),
                ),
            )),
            call_runtime,
            goto_hint::kNone,
        );
        WeakCollectionsBuiltinsAssembler::RemoveEntry(
            this as *mut WeakCollectionsBuiltinsAssembler,
            table,
            key_index,
            CodeAssembler::ChangeInt32ToIntPtr(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(number_of_elements),
            ),
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_cannot_be_held_weakly);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(
                &raw mut (*this).base.base.base,
            )),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, call_runtime);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_TNode_Object_T_1410::<JSWeakCollection, Smi>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                Runtime::kWeakCollectionDelete,
                TNode::<Object>::new_T::<Context>(context),
                collection,
                key,
                CodeStubAssembler::SmiTag(&raw mut (*this).base.base.base, hash),
            ),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: WeakCollectionDeleteDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // Helper that removes the entry with a given key from the backing store
        // (EphemeronHashTable) of a WeakMap or WeakSet.
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSWeakCollection(
        this: *mut Self,
        index: WeakCollectionDeleteDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSWeakCollection> {
        // Helper that removes the entry with a given key from the backing store
        // (EphemeronHashTable) of a WeakMap or WeakSet.
        CodeAssembler::Parameter_JSWeakCollection(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: WeakCollectionDeleteDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        // Helper that removes the entry with a given key from the backing store
        // (EphemeronHashTable) of a WeakMap or WeakSet.
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::ctor(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WeakCollectionDeleteAssembler_VTABLE.0.0.slots as *const rt::Table;
        // Helper that removes the entry with a given key from the backing store
        // (EphemeronHashTable) of a WeakMap or WeakSet.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::dtor(this as *mut WeakCollectionsBuiltinsAssembler);
    }
}

impl WeakCollectionsBuiltinsAssembler {
    pub unsafe fn AddToEphemeronHashTable(
        this: *mut Self,
        context: TNode<Context>,
        collection: TNode<JSWeakCollection>,
        key: TNode<HeapObject>,
        value: TNode<JSAny>,
        existing_entry: *const __Cr_function_fn_d212b,
    ) {
        rt::local!(call_runtime, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            call_runtime,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _call_runtime = rt::guard(call_runtime);
        rt::local!(if_no_hash, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_no_hash,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_no_hash = rt::guard(if_no_hash);
        rt::local!(if_not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_not_found,
            &raw mut (*this).base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_found = rt::guard(if_not_found);
        rt::local!(done, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(done, &raw mut (*this).base.base.base_CodeAssembler, CodeAssemblerLabel::kNonDeferred);
        let _done = rt::guard(done);
        let table = Self::LoadTable(this, collection);
        let capacity = Self::LoadTableCapacity(this, table);
        rt::local!(var_hash, TypedCodeAssemblerVariable<IntPtrT>);
        TypedCodeAssemblerVariable::<IntPtrT>::ctor_T::<{ PhiMachineRepresentationOf_IntPtrT }>(
            var_hash,
            Self::GetHash(this, key, if_no_hash),
            &raw mut (*this).base.base.base_CodeAssembler,
        );
        let _var_hash = rt::guard(var_hash);
        let key_index = Self::FindKeyIndexForKey(
            this,
            TNode::<HeapObject>::new_T::<EphemeronHashTable>(table),
            TNode::<Object>::new_T::<HeapObject>(key),
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_hash),
            capacity,
            if_not_found,
        );
        __Cr_function_fn_d212b::__Cr_call_T_T_T_const_7be6d(
            existing_entry,
            table,
            Self::ValueIndexFromKeyIndex(this, key_index),
            value,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_no_hash);
        TypedCodeAssemblerVariable::<IntPtrT>::op_assign(
            var_hash,
            CodeStubAssembler::SmiUntag(
                &raw mut (*this).base.base,
                Self::CreateIdentityHash(this, TNode::<Object>::new_T::<HeapObject>(key)),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, if_not_found);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, if_not_found);
        let number_of_deleted = Self::LoadNumberOfDeleted(this, table, 0);
        let number_of_elements = Self::LoadNumberOfElements(this, table, 1);
        // TODO(pwong): Port HashTable's Rehash() and EnsureCapacity() to CSA.
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<Word32T>(CodeAssembler::Word32Or_TNode_Word32T(
                &raw mut (*this).base.base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<BoolT>(Self::ShouldRehash(this, number_of_elements, number_of_deleted)),
                Self::InsufficientCapacityToAdd(
                    this,
                    CodeStubAssembler::TruncateIntPtrToInt32(&raw mut (*this).base.base, capacity),
                    number_of_elements,
                    number_of_deleted,
                ),
            )),
            call_runtime,
            goto_hint::kNone,
        );
        let insertion_key_index = Self::FindKeyIndexForInsertion(
            this,
            TNode::<HeapObject>::new_T::<EphemeronHashTable>(table),
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_hash),
            capacity,
        );
        Self::AddEntry(
            this,
            table,
            insertion_key_index,
            TNode::<Object>::new_T::<HeapObject>(key),
            TNode::<Object>::new_T::<JSAny>(value),
            number_of_elements,
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, call_runtime);
        CodeAssembler::CallRuntime_FunctionId_TNode_Object_T_T_T_T_1410::<
            JSWeakCollection,
            HeapObject,
            JSAny,
            Smi,
            Object,
        >(
            &raw mut (*this).base.base.base_CodeAssembler,
            Runtime::kWeakCollectionSet,
            TNode::<Object>::new_T::<Context>(context),
            collection,
            key,
            value,
            CodeStubAssembler::SmiTag(
                &raw mut (*this).base.base,
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_hash),
            ),
        );
        CodeAssembler::Goto(&raw mut (*this).base.base.base_CodeAssembler, done);
        CodeStubAssembler::Bind(&raw mut (*this).base.base, done);
    }
}

impl Generate {
    /// Helper that sets the key and value to the backing store (EphemeronHashTable)
    /// of a WeakMap or WeakSet.
    pub unsafe fn WeakCollectionSet(state: *mut CodeAssemblerState) {
        // Helper that sets the key and value to the backing store (EphemeronHashTable)
        // of a WeakMap or WeakSet.
        rt::local!(assembler, WeakCollectionSetAssembler);
        WeakCollectionSetAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WeakCollectionSet".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3162,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::WeakCollectionSet);
        WeakCollectionSetAssembler::GenerateWeakCollectionSetImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionSetAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionSetAssembler_vtable {
    pub destroy: unsafe fn(*mut WeakCollectionSetAssembler),
    pub delete: unsafe fn(*mut WeakCollectionSetAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut WeakCollectionSetAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut WeakCollectionSetAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut WeakCollectionSetAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for WeakCollectionSetAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakCollectionSetAssembler) { WeakCollectionSetAssembler::dtor(this) }
}

pub static WeakCollectionSetAssembler_VTABLE: rt::Const<(rt::VTable<WeakCollectionSetAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakCollectionSetAssembler_vtable {
            destroy: WeakCollectionSetAssembler::dtor,
            delete: |p0| unsafe {
                WeakCollectionSetAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl WeakCollectionSetAssembler {
    pub unsafe fn GenerateWeakCollectionSetImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            WeakCollectionSetDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cab8a.p() }),
        );
        let collection = Self::Parameter_JSWeakCollection(
            this,
            WeakCollectionSetDescriptor::kCollection,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_28395.p() }),
        );
        let key = Self::Parameter_HeapObject(
            this,
            WeakCollectionSetDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f269f.p() }),
        );
        let value = Self::Parameter_JSAny(
            this,
            WeakCollectionSetDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c21b9.p() }),
        );
        let store_at_existing_entry = WeakCollectionSetAssembler_GenerateWeakCollectionSetImpl_Lambda { this_: this };
        {
            rt::temp!(t_1, __Cr_function_fn_d212b);
            __Cr_function_fn_d212b::__Cr_ctor_Lambda_void_Lambda_647_da0c3(t_1.p(), store_at_existing_entry);
            WeakCollectionsBuiltinsAssembler::AddToEphemeronHashTable(
                this as *mut WeakCollectionsBuiltinsAssembler,
                context,
                collection,
                key,
                value,
                t_1.live(),
            );
        }
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSWeakCollection>(collection),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: WeakCollectionSetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // Helper that sets the key and value to the backing store (EphemeronHashTable)
        // of a WeakMap or WeakSet.
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_HeapObject(
        this: *mut Self,
        index: WeakCollectionSetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<HeapObject> {
        // Helper that sets the key and value to the backing store (EphemeronHashTable)
        // of a WeakMap or WeakSet.
        CodeAssembler::Parameter_HeapObject(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSWeakCollection(
        this: *mut Self,
        index: WeakCollectionSetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSWeakCollection> {
        // Helper that sets the key and value to the backing store (EphemeronHashTable)
        // of a WeakMap or WeakSet.
        CodeAssembler::Parameter_JSWeakCollection(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: WeakCollectionSetDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        // Helper that sets the key and value to the backing store (EphemeronHashTable)
        // of a WeakMap or WeakSet.
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::ctor(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WeakCollectionSetAssembler_VTABLE.0.0.slots as *const rt::Table;
        // Helper that sets the key and value to the backing store (EphemeronHashTable)
        // of a WeakMap or WeakSet.
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::dtor(this as *mut WeakCollectionsBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionSetAssembler_GenerateWeakCollectionSetImpl_Lambda {
    pub this_: *mut WeakCollectionSetAssembler,
}

impl WeakCollectionSetAssembler_GenerateWeakCollectionSetImpl_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        table: TNode<EphemeronHashTable>,
        entry_start: TNode<IntPtrT>,
        value: TNode<JSAny>,
    ) {
        CodeStubAssembler::StoreFixedArrayElement_IntPtrT_TNode_Object(
            &raw mut (*(*this).this_).base.base.base,
            TNode::<FixedArray>::new_T::<EphemeronHashTable>(table),
            entry_start,
            TNode::<Object>::new_T::<JSAny>(value),
            UPDATE_WRITE_BARRIER,
            0,
            check_bounds::kAlways,
        );
    }
}

impl Generate {
    pub unsafe fn WeakMapPrototypeDelete(state: *mut CodeAssemblerState) {
        rt::local!(assembler, WeakMapPrototypeDeleteAssembler);
        WeakMapPrototypeDeleteAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WeakMapPrototypeDelete".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3181,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::WeakMapPrototypeDelete);
        WeakMapPrototypeDeleteAssembler::GenerateWeakMapPrototypeDeleteImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeDeleteAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for WeakMapPrototypeDeleteAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakMapPrototypeDeleteAssembler) { WeakMapPrototypeDeleteAssembler::dtor(this) }
}

impl WeakMapPrototypeDeleteAssembler {
    pub unsafe fn GenerateWeakMapPrototypeDeleteImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_WeakMapPrototypeDelete_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3cd75.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_WeakMapPrototypeDelete_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8b9b9.p() }),
        );
        let mut key = Self::Parameter_Object(
            this,
            Builtin_WeakMapPrototypeDelete_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_49892.p() }),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            this as *mut CodeStubAssembler,
            context,
            receiver,
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.delete".as_ptr(),
        );
        // This check breaks a known exploitation technique. See crbug.com/1263462
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<BoolT>>);
            __Cr_function_7c2b3::<TNode<BoolT>>::__Cr_ctor_Lambda_void_Lambda_647_eb931(
                t_1.p(),
                WeakMapPrototypeDeleteAssembler_GenerateWeakMapPrototypeDeleteImpl_Lambda {
                    this_: this,
                    key: &raw mut key,
                },
            );
            CodeStubAssembler::internal_Check_function_fn_ref_i8_ptr_initializer_list_pair_TN_99e59(
                this as *mut CodeStubAssembler,
                t_1.live(),
                c"TaggedNotEqual(key, TheHoleConstant())".as_ptr(),
                initializer_list::<pair_TNode_Object_const_i8_ptr>::new(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_44aae.p() }),
            );
        }
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<Object, Object, Object>(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::WeakCollectionDelete,
                TNode::<Object>::new_T::<Context>(context),
                receiver,
                key,
            ),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_WeakMapPrototypeDelete_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_WeakMapPrototypeDelete_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeDeleteAssembler_GenerateWeakMapPrototypeDeleteImpl_Lambda {
    pub this_: *mut WeakMapPrototypeDeleteAssembler,
    pub key: *mut TNode<Object>,
}

impl WeakMapPrototypeDeleteAssembler_GenerateWeakMapPrototypeDeleteImpl_Lambda {
    /// This check breaks a known exploitation technique. See crbug.com/1263462
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        // This check breaks a known exploitation technique. See crbug.com/1263462
        CodeStubAssembler::TaggedNotEqual(
            (*this).this_ as *mut CodeStubAssembler,
            TNode::<Union_Smi_Object_aab6>::new_T::<Object>(*(*this).key),
            TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<TheHole>>(CodeStubAssembler::TheHoleConstant(
                (*this).this_ as *mut CodeStubAssembler,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_81e9a.p() }),
        )
    }
}

impl Generate {
    pub unsafe fn WeakMapPrototypeSet(state: *mut CodeAssemblerState) {
        rt::local!(assembler, WeakMapPrototypeSetAssembler);
        WeakMapPrototypeSetAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WeakMapPrototypeSet".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3195,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::WeakMapPrototypeSet);
        WeakMapPrototypeSetAssembler::GenerateWeakMapPrototypeSetImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeSetAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeSetAssembler_vtable {
    pub destroy: unsafe fn(*mut WeakMapPrototypeSetAssembler),
    pub delete: unsafe fn(*mut WeakMapPrototypeSetAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut WeakMapPrototypeSetAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut WeakMapPrototypeSetAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut WeakMapPrototypeSetAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for WeakMapPrototypeSetAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakMapPrototypeSetAssembler) { WeakMapPrototypeSetAssembler::dtor(this) }
}

pub static WeakMapPrototypeSetAssembler_VTABLE: rt::Const<(rt::VTable<WeakMapPrototypeSetAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapPrototypeSetAssembler_vtable {
            destroy: WeakMapPrototypeSetAssembler::dtor,
            delete: |p0| unsafe {
                WeakMapPrototypeSetAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl WeakMapPrototypeSetAssembler {
    pub unsafe fn GenerateWeakMapPrototypeSetImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_WeakMapPrototypeSet_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_41324.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_WeakMapPrototypeSet_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_62b42.p() }),
        );
        let key = Self::Parameter_Object(
            this,
            Builtin_WeakMapPrototypeSet_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1e217.p() }),
        );
        let value = Self::Parameter_Object(
            this,
            Builtin_WeakMapPrototypeSet_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a50c5.p() }),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.set".as_ptr(),
        );
        rt::local!(throw_invalid_key, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            throw_invalid_key,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _throw_invalid_key = rt::guard(throw_invalid_key);
        BaseCollectionsAssembler::GotoIfCannotBeHeldWeakly(&raw mut (*this).base.base, key, throw_invalid_key);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<Object, Object, Object, Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                builtin::WeakCollectionSet,
                TNode::<Object>::new_T::<Context>(context),
                receiver,
                key,
                value,
            ),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, throw_invalid_key);
        CodeStubAssembler::ThrowTypeError(
            &raw mut (*this).base.base.base,
            context,
            message_template::kInvalidWeakMapKey,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_WeakMapPrototypeSet_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_WeakMapPrototypeSet_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::ctor(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WeakMapPrototypeSetAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::dtor(this as *mut WeakCollectionsBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn WeakMapPrototypeGetOrInsert(state: *mut CodeAssemblerState) {
        rt::local!(assembler, WeakMapPrototypeGetOrInsertAssembler);
        WeakMapPrototypeGetOrInsertAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WeakMapPrototypeGetOrInsert".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3214,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base,
            builtin::WeakMapPrototypeGetOrInsert,
        );
        WeakMapPrototypeGetOrInsertAssembler::GenerateWeakMapPrototypeGetOrInsertImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeGetOrInsertAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeGetOrInsertAssembler_vtable {
    pub destroy: unsafe fn(*mut WeakMapPrototypeGetOrInsertAssembler),
    pub delete: unsafe fn(*mut WeakMapPrototypeGetOrInsertAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut WeakMapPrototypeGetOrInsertAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut WeakMapPrototypeGetOrInsertAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable: unsafe fn(
        *mut WeakMapPrototypeGetOrInsertAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
    ) -> TNode<HeapObject>,
}

impl rt::Destroy for WeakMapPrototypeGetOrInsertAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakMapPrototypeGetOrInsertAssembler) {
        WeakMapPrototypeGetOrInsertAssembler::dtor(this)
    }
}

pub static WeakMapPrototypeGetOrInsertAssembler_VTABLE: rt::Const<(
    rt::VTable<WeakMapPrototypeGetOrInsertAssembler_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakMapPrototypeGetOrInsertAssembler_vtable {
        destroy: WeakMapPrototypeGetOrInsertAssembler::dtor,
        delete: |p0| unsafe {
            WeakMapPrototypeGetOrInsertAssembler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            WeakCollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                p0 as *mut WeakCollectionsBuiltinsAssembler,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
            WeakCollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                p0 as *mut WeakCollectionsBuiltinsAssembler,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        AllocateTable: |p0, p1, p2| unsafe {
            WeakCollectionsBuiltinsAssembler::AllocateTable(
                p0 as *mut WeakCollectionsBuiltinsAssembler,
                p1,
                rt::same_bytes(p2),
            )
        },
    },
},));

impl WeakMapPrototypeGetOrInsertAssembler {
    pub unsafe fn GenerateWeakMapPrototypeGetOrInsertImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d460f.p() }),
        );
        let orig_receiver = Self::Parameter_JSAny(
            this,
            Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4b23e.p() }),
        );
        let key = Self::Parameter_Object(
            this,
            Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c0ed9.p() }),
        );
        let orig_value = Self::Parameter_JSAny(
            this,
            Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8626f.p() }),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(orig_receiver),
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.getOrInsert".as_ptr(),
        );
        let receiver = <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSWeakMap_JSWeakMap(
            &mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        rt::local!(throw_invalid_key, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            throw_invalid_key,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _throw_invalid_key = rt::guard(throw_invalid_key);
        BaseCollectionsAssembler::GotoIfCannotBeHeldWeakly(&raw mut (*this).base.base, key, throw_invalid_key);
        rt::local!(value, TypedCodeAssemblerVariable<JSAny>);
        TypedCodeAssemblerVariable::<JSAny>::ctor_T::<{ PhiMachineRepresentationOf_JSAny }>(
            value,
            orig_value,
            &raw mut (*this).base.base.base.base_CodeAssembler,
        );
        let _value = rt::guard(value);
        let existing_entry =
            WeakMapPrototypeGetOrInsertAssembler_GenerateWeakMapPrototypeGetOrInsertImpl_Lambda { this_: this, value };
        {
            rt::temp!(t_1, __Cr_function_fn_d212b);
            WeakCollectionsBuiltinsAssembler::AddToEphemeronHashTable(
                this as *mut WeakCollectionsBuiltinsAssembler,
                context,
                TNode::<JSWeakCollection>::new_T::<JSWeakMap>(receiver),
                <CodeAssembler_CheckedNode<Object, true>>::to_TNode_HeapObject(&mut CodeAssembler::Cast_T::<Object>(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    key,
                    rt::EMPTY.as_ptr(),
                )),
                orig_value,
                {
                    __Cr_function_fn_d212b::__Cr_ctor_Lambda_void_Lambda_647_0e2b6(t_1.p(), existing_entry);
                    t_1.live()
                },
            );
        }
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSAny>(TypedCodeAssemblerVariable::<JSAny>::value(value)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, throw_invalid_key);
        CodeStubAssembler::ThrowTypeError(
            &raw mut (*this).base.base.base,
            context,
            message_template::kInvalidWeakMapKey,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::ctor(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WeakMapPrototypeGetOrInsertAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::dtor(this as *mut WeakCollectionsBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeGetOrInsertAssembler_GenerateWeakMapPrototypeGetOrInsertImpl_Lambda {
    pub this_: *mut WeakMapPrototypeGetOrInsertAssembler,
    pub value: *mut TypedCodeAssemblerVariable<JSAny>,
}

impl WeakMapPrototypeGetOrInsertAssembler_GenerateWeakMapPrototypeGetOrInsertImpl_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        table: TNode<EphemeronHashTable>,
        entry_start: TNode<IntPtrT>,
        unused_: TNode<JSAny>,
    ) {
        TypedCodeAssemblerVariable::<JSAny>::op_assign(
            (*this).value,
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*(*this).this_).base.base.base.base_CodeAssembler,
                CodeStubAssembler::LoadFixedArrayElement_IntPtrT(
                    &raw mut (*(*this).this_).base.base.base,
                    TNode::<FixedArray>::new_T::<EphemeronHashTable>(table),
                    entry_start,
                    0,
                    check_bounds::kAlways,
                ),
                rt::EMPTY.as_ptr(),
            )),
        );
    }
}

impl Generate {
    pub unsafe fn WeakMapPrototypeGetOrInsertComputed(state: *mut CodeAssemblerState) {
        rt::local!(assembler, WeakMapPrototypeGetOrInsertComputedAssembler);
        WeakMapPrototypeGetOrInsertComputedAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WeakMapPrototypeGetOrInsertComputed".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3243,
        );
        CodeStubAssembler::EmitBuiltinProlog(
            &raw mut (*assembler).base.base.base,
            builtin::WeakMapPrototypeGetOrInsertComputed,
        );
        WeakMapPrototypeGetOrInsertComputedAssembler::GenerateWeakMapPrototypeGetOrInsertComputedImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeGetOrInsertComputedAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapPrototypeGetOrInsertComputedAssembler_vtable {
    pub destroy: unsafe fn(*mut WeakMapPrototypeGetOrInsertComputedAssembler),
    pub delete: unsafe fn(*mut WeakMapPrototypeGetOrInsertComputedAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut WeakMapPrototypeGetOrInsertComputedAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut WeakMapPrototypeGetOrInsertComputedAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable: unsafe fn(
        *mut WeakMapPrototypeGetOrInsertComputedAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
    ) -> TNode<HeapObject>,
}

impl rt::Destroy for WeakMapPrototypeGetOrInsertComputedAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakMapPrototypeGetOrInsertComputedAssembler) {
        WeakMapPrototypeGetOrInsertComputedAssembler::dtor(this)
    }
}

pub static WeakMapPrototypeGetOrInsertComputedAssembler_VTABLE: rt::Const<(
    rt::VTable<WeakMapPrototypeGetOrInsertComputedAssembler_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakMapPrototypeGetOrInsertComputedAssembler_vtable {
        destroy: WeakMapPrototypeGetOrInsertComputedAssembler::dtor,
        delete: |p0| unsafe {
            WeakMapPrototypeGetOrInsertComputedAssembler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            WeakCollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                p0 as *mut WeakCollectionsBuiltinsAssembler,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                p4,
                p5,
                p6,
            )
        },
        AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
            WeakCollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                p0 as *mut WeakCollectionsBuiltinsAssembler,
                p1,
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        AllocateTable: |p0, p1, p2| unsafe {
            WeakCollectionsBuiltinsAssembler::AllocateTable(
                p0 as *mut WeakCollectionsBuiltinsAssembler,
                p1,
                rt::same_bytes(p2),
            )
        },
    },
},));

impl WeakMapPrototypeGetOrInsertComputedAssembler {
    pub unsafe fn GenerateWeakMapPrototypeGetOrInsertComputedImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c8f8d.p() }),
        );
        let orig_receiver = Self::Parameter_JSAny(
            this,
            Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5b33d.p() }),
        );
        let key = Self::Parameter_Object(
            this,
            Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_2afd1.p() }),
        );
        let callback = Self::Parameter_Object(
            this,
            Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor::kCallbackfn,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f9284.p() }),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(orig_receiver),
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap.prototype.getOrInsertComputed".as_ptr(),
        );
        let receiver = <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSWeakMap_JSWeakMap(
            &mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        CodeStubAssembler::ThrowIfNotCallable(
            &raw mut (*this).base.base.base,
            context,
            callback,
            c"WeakMap.prototype.getOrInsertComputed".as_ptr(),
        );
        rt::local!(throw_invalid_key, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            throw_invalid_key,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _throw_invalid_key = rt::guard(throw_invalid_key);
        BaseCollectionsAssembler::GotoIfCannotBeHeldWeakly(&raw mut (*this).base.base, key, throw_invalid_key);
        rt::local!(if_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_found = rt::guard(if_found);
        rt::local!(if_not_found, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            if_not_found,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _if_not_found = rt::guard(if_not_found);
        let res = WeakCollectionsBuiltinsAssembler::TableGetIfExists(
            this as *mut WeakCollectionsBuiltinsAssembler,
            context,
            receiver,
            WeakCollectionsBuiltinsAssembler::LoadTable(
                this as *mut WeakCollectionsBuiltinsAssembler,
                TNode::<JSWeakCollection>::new_T::<JSWeakMap>(receiver),
            ),
            <CodeAssembler_CheckedNode<Object, true>>::to_TNode_JSAny(&mut CodeAssembler::Cast_T::<Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                key,
                rt::EMPTY.as_ptr(),
            )),
            if_found,
            if_not_found,
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_found);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<JSAny>(res),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, if_not_found);
        let value =
            TNode::<Object>::new_T::<JSAny>(CodeStubAssembler::Call_TNode_Context_TNode_Object_TNode_JSAny_T_51::<
                Object,
            >(
                &raw mut (*this).base.base.base,
                context,
                callback,
                TNode::<JSAny>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                    &raw mut (*this).base.base.base,
                )),
                key,
            ));
        // NOTE: The WeakMap may have been modified during execution of _callback_.
        // TODO(olivf): Add a fastcase similar to GetOrInsert for when it doesn't.

        CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<JSWeakMap, Object, Object, Object>(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            builtin::WeakCollectionSet,
            TNode::<Object>::new_T::<Context>(context),
            receiver,
            key,
            value,
        );
        CodeAssembler::Return_TNode_Object(&raw mut (*this).base.base.base.base_CodeAssembler, value);
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, throw_invalid_key);
        CodeStubAssembler::ThrowTypeError(
            &raw mut (*this).base.base.base,
            context,
            message_template::kInvalidWeakMapKey,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::ctor(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr =
            &raw const WeakMapPrototypeGetOrInsertComputedAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::dtor(this as *mut WeakCollectionsBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn WeakSetPrototypeAdd(state: *mut CodeAssemblerState) {
        rt::local!(assembler, WeakSetPrototypeAddAssembler);
        WeakSetPrototypeAddAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WeakSetPrototypeAdd".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3277,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::WeakSetPrototypeAdd);
        WeakSetPrototypeAddAssembler::GenerateWeakSetPrototypeAddImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetPrototypeAddAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetPrototypeAddAssembler_vtable {
    pub destroy: unsafe fn(*mut WeakSetPrototypeAddAssembler),
    pub delete: unsafe fn(*mut WeakSetPrototypeAddAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut WeakSetPrototypeAddAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut WeakSetPrototypeAddAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut WeakSetPrototypeAddAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for WeakSetPrototypeAddAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakSetPrototypeAddAssembler) { WeakSetPrototypeAddAssembler::dtor(this) }
}

pub static WeakSetPrototypeAddAssembler_VTABLE: rt::Const<(rt::VTable<WeakSetPrototypeAddAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakSetPrototypeAddAssembler_vtable {
            destroy: WeakSetPrototypeAddAssembler::dtor,
            delete: |p0| unsafe {
                WeakSetPrototypeAddAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl WeakSetPrototypeAddAssembler {
    pub unsafe fn GenerateWeakSetPrototypeAddImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_WeakSetPrototypeAdd_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_60cb4.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_WeakSetPrototypeAdd_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8187e.p() }),
        );
        let value = Self::Parameter_Object(
            this,
            Builtin_WeakSetPrototypeAdd_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_650f8.p() }),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            receiver,
            instance_types::JS_WEAK_SET_TYPE,
            c"WeakSet.prototype.add".as_ptr(),
        );
        rt::local!(throw_invalid_value, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            throw_invalid_value,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _throw_invalid_value = rt::guard(throw_invalid_value);
        BaseCollectionsAssembler::GotoIfCannotBeHeldWeakly(&raw mut (*this).base.base, value, throw_invalid_value);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_T_1449::<Object, Object, ReadOnly<True>, Object>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                builtin::WeakCollectionSet,
                TNode::<Object>::new_T::<Context>(context),
                receiver,
                value,
                CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base),
            ),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, throw_invalid_value);
        CodeStubAssembler::ThrowTypeError(
            &raw mut (*this).base.base.base,
            context,
            message_template::kInvalidWeakSetValue,
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_WeakSetPrototypeAdd_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_WeakSetPrototypeAdd_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::ctor(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WeakSetPrototypeAddAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::dtor(this as *mut WeakCollectionsBuiltinsAssembler);
    }
}

impl Generate {
    pub unsafe fn WeakSetPrototypeDelete(state: *mut CodeAssemblerState) {
        rt::local!(assembler, WeakSetPrototypeDeleteAssembler);
        WeakSetPrototypeDeleteAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WeakSetPrototypeDelete".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3295,
        );
        CodeStubAssembler::EmitBuiltinProlog(assembler as *mut CodeStubAssembler, builtin::WeakSetPrototypeDelete);
        WeakSetPrototypeDeleteAssembler::GenerateWeakSetPrototypeDeleteImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetPrototypeDeleteAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for WeakSetPrototypeDeleteAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakSetPrototypeDeleteAssembler) { WeakSetPrototypeDeleteAssembler::dtor(this) }
}

impl WeakSetPrototypeDeleteAssembler {
    pub unsafe fn GenerateWeakSetPrototypeDeleteImpl(this: *mut Self) {
        let context = Self::Parameter_Context(
            this,
            Builtin_WeakSetPrototypeDelete_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bbe8f.p() }),
        );
        let receiver = Self::Parameter_Object(
            this,
            Builtin_WeakSetPrototypeDelete_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_78241.p() }),
        );
        let mut value = Self::Parameter_Object(
            this,
            Builtin_WeakSetPrototypeDelete_InterfaceDescriptor::kValue,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fe814.p() }),
        );
        CodeStubAssembler::ThrowIfNotInstanceType(
            this as *mut CodeStubAssembler,
            context,
            receiver,
            instance_types::JS_WEAK_SET_TYPE,
            c"WeakSet.prototype.delete".as_ptr(),
        );
        // This check breaks a known exploitation technique. See crbug.com/1263462
        {
            rt::temp!(t_1, __Cr_function_7c2b3<TNode<BoolT>>);
            __Cr_function_7c2b3::<TNode<BoolT>>::__Cr_ctor_Lambda_void_Lambda_647_3f82e(
                t_1.p(),
                WeakSetPrototypeDeleteAssembler_GenerateWeakSetPrototypeDeleteImpl_Lambda {
                    this_: this,
                    value: &raw mut value,
                },
            );
            CodeStubAssembler::internal_Check_function_fn_ref_i8_ptr_initializer_list_pair_TN_99e59(
                this as *mut CodeStubAssembler,
                t_1.live(),
                c"TaggedNotEqual(value, TheHoleConstant())".as_ptr(),
                initializer_list::<pair_TNode_Object_const_i8_ptr>::new(),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_a9572.p() }),
            );
        }
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base_CodeAssembler,
            CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<Object, Object, Object>(
                &raw mut (*this).base.base_CodeAssembler,
                builtin::WeakCollectionDelete,
                TNode::<Object>::new_T::<Context>(context),
                receiver,
                value,
            ),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_WeakSetPrototypeDelete_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_Object(
        this: *mut Self,
        index: Builtin_WeakSetPrototypeDelete_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Object> {
        CodeAssembler::Parameter_Object(&raw mut (*this).base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetPrototypeDeleteAssembler_GenerateWeakSetPrototypeDeleteImpl_Lambda {
    pub this_: *mut WeakSetPrototypeDeleteAssembler,
    pub value: *mut TNode<Object>,
}

impl WeakSetPrototypeDeleteAssembler_GenerateWeakSetPrototypeDeleteImpl_Lambda {
    /// This check breaks a known exploitation technique. See crbug.com/1263462
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<BoolT> {
        // This check breaks a known exploitation technique. See crbug.com/1263462
        CodeStubAssembler::TaggedNotEqual(
            (*this).this_ as *mut CodeStubAssembler,
            TNode::<Union_Smi_Object_aab6>::new_T::<Object>(*(*this).value),
            TNode::<Union_Smi_Object_aab6>::new_T::<ReadOnly<TheHole>>(CodeStubAssembler::TheHoleConstant(
                (*this).this_ as *mut CodeStubAssembler,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_db4d3.p() }),
        )
    }
}

impl Generate {
    pub unsafe fn WeakSetPrototypeHas(state: *mut CodeAssemblerState) {
        rt::local!(assembler, WeakSetPrototypeHasAssembler);
        WeakSetPrototypeHasAssembler::ctor(assembler, state);
        let _assembler = rt::guard(assembler);
        CodeAssemblerState::SetInitialDebugInformation(
            state,
            c"WeakSetPrototypeHas".as_ptr(),
            c"../../src/builtins/builtins-collections-gen.cc".as_ptr(),
            3309,
        );
        CodeStubAssembler::EmitBuiltinProlog(&raw mut (*assembler).base.base.base, builtin::WeakSetPrototypeHas);
        WeakSetPrototypeHasAssembler::GenerateWeakSetPrototypeHasImpl(assembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetPrototypeHasAssembler {
    pub base: WeakCollectionsBuiltinsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetPrototypeHasAssembler_vtable {
    pub destroy: unsafe fn(*mut WeakSetPrototypeHasAssembler),
    pub delete: unsafe fn(*mut WeakSetPrototypeHasAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut WeakSetPrototypeHasAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut WeakSetPrototypeHasAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut WeakSetPrototypeHasAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for WeakSetPrototypeHasAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakSetPrototypeHasAssembler) { WeakSetPrototypeHasAssembler::dtor(this) }
}

pub static WeakSetPrototypeHasAssembler_VTABLE: rt::Const<(rt::VTable<WeakSetPrototypeHasAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakSetPrototypeHasAssembler_vtable {
            destroy: WeakSetPrototypeHasAssembler::dtor,
            delete: |p0| unsafe {
                WeakSetPrototypeHasAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::AllocateTable(
                    p0 as *mut WeakCollectionsBuiltinsAssembler,
                    p1,
                    rt::same_bytes(p2),
                )
            },
        },
    },));

impl WeakSetPrototypeHasAssembler {
    pub unsafe fn GenerateWeakSetPrototypeHasImpl(this: *mut Self) {
        let orig_receiver = Self::Parameter_JSAny(
            this,
            Builtin_WeakSetPrototypeHas_InterfaceDescriptor::kReceiver,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_25bf6.p() }),
        );
        let key = Self::Parameter_JSAny(
            this,
            Builtin_WeakSetPrototypeHas_InterfaceDescriptor::kKey,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e6a3c.p() }),
        );
        let context = Self::Parameter_Context(
            this,
            Builtin_WeakSetPrototypeHas_InterfaceDescriptor::kContext,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_fc774.p() }),
        );
        rt::local!(return_false, CodeAssemblerLabel);
        CodeAssemblerLabel::ctor(
            return_false,
            &raw mut (*this).base.base.base.base_CodeAssembler,
            CodeAssemblerLabel::kNonDeferred,
        );
        let _return_false = rt::guard(return_false);
        CodeStubAssembler::ThrowIfNotInstanceType(
            &raw mut (*this).base.base.base,
            context,
            TNode::<Object>::new_T::<JSAny>(orig_receiver),
            instance_types::JS_WEAK_SET_TYPE,
            c"WeakSet.prototype.has".as_ptr(),
        );
        let receiver = <CodeAssembler_CheckedNode<JSAny, true>>::to_TNode_JSWeakSet_JSWeakSet(
            &mut CodeAssembler::Cast_T::<JSAny>(
                &raw mut (*this).base.base.base.base_CodeAssembler,
                orig_receiver,
                rt::EMPTY.as_ptr(),
            ),
        );
        let table = WeakCollectionsBuiltinsAssembler::LoadTable(
            this as *mut WeakCollectionsBuiltinsAssembler,
            TNode::<JSWeakCollection>::new_T::<JSWeakSet>(receiver),
        );
        let index = CodeAssembler::CallBuiltin_Builtin_TNode_Object_T_T_1449::<EphemeronHashTable, JSAny, Object>(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            builtin::WeakMapLookupHashIndex,
            TNode::<Object>::new_T::<Context>(context),
            table,
            key,
        );
        CodeAssembler::GotoIf(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<IntegralT>::new_T::<BoolT>(CodeStubAssembler::TaggedEqual(
                &raw mut (*this).base.base.base,
                TNode::<Union_Smi_Object_aab6>::new_T::<Object>(index),
                TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(CodeAssembler::SmiConstant(
                    &raw mut (*this).base.base.base.base_CodeAssembler,
                    -1,
                )),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5f92b.p() }),
            )),
            return_false,
            goto_hint::kNone,
        );
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<True>>(CodeStubAssembler::TrueConstant(&raw mut (*this).base.base.base)),
        );
        CodeStubAssembler::Bind(&raw mut (*this).base.base.base, return_false);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*this).base.base.base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<False>>(CodeStubAssembler::FalseConstant(
                &raw mut (*this).base.base.base,
            )),
        );
    }

    #[inline]
    pub unsafe fn Parameter_Context(
        this: *mut Self,
        index: Builtin_WeakSetPrototypeHas_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<Context> {
        CodeAssembler::Parameter_Context(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn Parameter_JSAny(
        this: *mut Self,
        index: Builtin_WeakSetPrototypeHas_InterfaceDescriptor_ParameterIndices,
        loc: SourceLocation,
    ) -> TNode<JSAny> {
        CodeAssembler::Parameter_JSAny(&raw mut (*this).base.base.base.base_CodeAssembler, index, loc)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        WeakCollectionsBuiltinsAssembler::ctor(this as *mut WeakCollectionsBuiltinsAssembler, state);
        (*this).base.base.vptr = &raw const WeakSetPrototypeHasAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WeakCollectionsBuiltinsAssembler::dtor(this as *mut WeakCollectionsBuiltinsAssembler);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssembler_vtable {
    pub destroy: unsafe fn(*mut BaseCollectionsAssembler),
    pub delete: unsafe fn(*mut BaseCollectionsAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut BaseCollectionsAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut BaseCollectionsAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut BaseCollectionsAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseCollectionsAssembler {
    pub vptr: *const rt::Table,
    pub base: CodeStubAssembler,
}

pub static BaseCollectionsAssembler_VTABLE: rt::Const<(rt::VTable<BaseCollectionsAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BaseCollectionsAssembler_vtable {
            destroy: BaseCollectionsAssembler::dtor,
            delete: |p0| unsafe {
                BaseCollectionsAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| rt::pure_virtual(),
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| rt::pure_virtual(),
            AllocateTable: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl BaseCollectionsAssembler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(&raw mut (*this).base, state);
        (*this).vptr = &raw const BaseCollectionsAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(&raw mut (*this).base); }
}

pub type BaseCollectionsAssembler_Variant = u32;
impl BaseCollectionsAssembler {
    pub const kMap: BaseCollectionsAssembler_Variant = 0;
    pub const kSet: BaseCollectionsAssembler_Variant = 1;
    pub const kWeakMap: BaseCollectionsAssembler_Variant = 2;
    pub const kWeakSet: BaseCollectionsAssembler_Variant = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler {
    pub base: BaseCollectionsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_vtable {
    pub destroy: unsafe fn(*mut CollectionsBuiltinsAssembler),
    pub delete: unsafe fn(*mut CollectionsBuiltinsAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut CollectionsBuiltinsAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut CollectionsBuiltinsAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut CollectionsBuiltinsAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for CollectionsBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CollectionsBuiltinsAssembler) { CollectionsBuiltinsAssembler::dtor(this) }
}

pub static CollectionsBuiltinsAssembler_VTABLE: rt::Const<(rt::VTable<CollectionsBuiltinsAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CollectionsBuiltinsAssembler_vtable {
            destroy: CollectionsBuiltinsAssembler::dtor,
            delete: |p0| unsafe {
                CollectionsBuiltinsAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                CollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                CollectionsBuiltinsAssembler::AllocateTable(p0, p1, rt::same_bytes(p2))
            },
        },
    },));

impl CollectionsBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BaseCollectionsAssembler::dtor(this as *mut BaseCollectionsAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        BaseCollectionsAssembler::ctor(this as *mut BaseCollectionsAssembler, state);
        (*this).base.vptr = &raw const CollectionsBuiltinsAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    /// Methods after this point should really be protected but are exposed for
    /// Torque.
    #[inline]
    pub unsafe fn UnsafeStoreValueInOrderedHashMapEntry(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        value: TNode<Object>,
        entry: TNode<IntPtrT>,
    ) {
        Self::StoreValueInOrderedHashMapEntry(this, table, value, entry, check_bounds::kDebugOnly);
    }

    #[inline]
    pub unsafe fn AddNewToOrderedHashSet(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        key: TNode<JSAny>,
        number_of_buckets: TNode<IntPtrT>,
        occupancy: TNode<IntPtrT>,
    ) {
        rt::local!(store_at_new_entry, __Cr_function_fn_96454);
        __Cr_function_fn_96454::__Cr_ctor_Lambda_void_Lambda_647_9f0b6(
            store_at_new_entry,
            CollectionsBuiltinsAssembler_AddNewToOrderedHashSet_Lambda { this_: this, key },
        );
        let _store_at_new_entry = rt::guard(store_at_new_entry);
        Self::AddNewToOrderedHashTable_OrderedHashSet(
            this,
            table,
            key,
            number_of_buckets,
            occupancy,
            store_at_new_entry,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectionsBuiltinsAssembler_AddNewToOrderedHashSet_Lambda {
    pub this_: *mut CollectionsBuiltinsAssembler,
    pub key: TNode<JSAny>,
}

impl CollectionsBuiltinsAssembler_AddNewToOrderedHashSet_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, table: TNode<OrderedHashSet>, entry_start: TNode<IntPtrT>) {
        CollectionsBuiltinsAssembler::UnsafeStoreKeyInOrderedHashSetEntry(
            (*this).this_,
            table,
            TNode::<Object>::new_T::<JSAny>((*this).key),
            entry_start,
        );
    }
}

impl CollectionsBuiltinsAssembler {
    #[inline]
    pub unsafe fn UnsafeStoreKeyValueInOrderedHashMapEntry(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        key: TNode<Object>,
        value: TNode<Object>,
        entry: TNode<IntPtrT>,
    ) {
        Self::StoreKeyValueInOrderedHashMapEntry(this, table, key, value, entry, check_bounds::kDebugOnly);
    }

    #[inline]
    pub unsafe fn UnsafeStoreKeyInOrderedHashSetEntry(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        key: TNode<Object>,
        entry: TNode<IntPtrT>,
    ) {
        Self::StoreKeyInOrderedHashSetEntry(this, table, key, entry, check_bounds::kDebugOnly);
    }

    #[inline]
    pub unsafe fn UnsafeLoadValueFromOrderedHashMapEntry(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        entry: TNode<IntPtrT>,
    ) -> TNode<Union_Smi_HeapNumber_bc61> {
        Self::LoadValueFromOrderedHashMapEntry(this, table, entry, check_bounds::kDebugOnly)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionsBuiltinsAssembler {
    pub base: BaseCollectionsAssembler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCollectionsBuiltinsAssembler_vtable {
    pub destroy: unsafe fn(*mut WeakCollectionsBuiltinsAssembler),
    pub delete: unsafe fn(*mut WeakCollectionsBuiltinsAssembler),
    pub GetEntriesIfFastCollectionOrIterable: unsafe fn(
        *mut WeakCollectionsBuiltinsAssembler,
        BaseCollectionsAssembler_Variant,
        usize,
        usize,
        *mut TypedCodeAssemblerVariable<HeapObject>,
        *mut TypedCodeAssemblerVariable<IntPtrT>,
        *mut CodeAssemblerLabel,
    ),
    pub AddConstructorEntriesFromFastCollection:
        unsafe fn(*mut WeakCollectionsBuiltinsAssembler, BaseCollectionsAssembler_Variant, usize, usize),
    pub AllocateTable:
        unsafe fn(*mut WeakCollectionsBuiltinsAssembler, BaseCollectionsAssembler_Variant, usize) -> TNode<HeapObject>,
}

impl rt::Destroy for WeakCollectionsBuiltinsAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut WeakCollectionsBuiltinsAssembler) { WeakCollectionsBuiltinsAssembler::dtor(this) }
}

pub static WeakCollectionsBuiltinsAssembler_VTABLE: rt::Const<(rt::VTable<WeakCollectionsBuiltinsAssembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakCollectionsBuiltinsAssembler_vtable {
            destroy: WeakCollectionsBuiltinsAssembler::dtor,
            delete: |p0| unsafe {
                WeakCollectionsBuiltinsAssembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetEntriesIfFastCollectionOrIterable: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                WeakCollectionsBuiltinsAssembler::GetEntriesIfFastCollectionOrIterable(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    p4,
                    p5,
                    p6,
                )
            },
            AddConstructorEntriesFromFastCollection: |p0, p1, p2, p3| unsafe {
                WeakCollectionsBuiltinsAssembler::AddConstructorEntriesFromFastCollection(
                    p0,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            AllocateTable: |p0, p1, p2| unsafe {
                WeakCollectionsBuiltinsAssembler::AllocateTable(p0, p1, rt::same_bytes(p2))
            },
        },
    },));

impl WeakCollectionsBuiltinsAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BaseCollectionsAssembler::dtor(this as *mut BaseCollectionsAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        BaseCollectionsAssembler::ctor(this as *mut BaseCollectionsAssembler, state);
        (*this).base.vptr = &raw const WeakCollectionsBuiltinsAssembler_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn GetEntriesIfFastCollectionOrIterable(
        this: *mut Self,
        variant: BaseCollectionsAssembler_Variant,
        initial_entries: TNode<Object>,
        context: TNode<Context>,
        var_entries_table: *mut TypedCodeAssemblerVariable<HeapObject>,
        var_number_of_elements: *mut TypedCodeAssemblerVariable<IntPtrT>,
        if_not_fast_collection: *mut CodeAssemblerLabel,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn AddConstructorEntriesFromFastCollection(
        this: *mut Self,
        variant: BaseCollectionsAssembler_Variant,
        collection: TNode<HeapObject>,
        source_table: TNode<HeapObject>,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}
