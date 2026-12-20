// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-collections-gen.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{function_98, function_99};
use crate::lib::initializer_list::initializer_list;
use crate::lib::source_location::source_location;
use crate::lib::utility::{PairOrderedHashMap, PairOrderedHashSet};
use crate::src::base::flags::Flags;
use crate::src::builtins::builtins_collections_gen::{
    CollectionsBuiltinsAssembler, MapConstructorAssembler, MapPrototypeForEachAssembler, SetConstructorAssembler,
    SetPrototypeForEachAssembler, TransitionAndUpdateClosure, WeakMapConstructorAssembler, WeakSetConstructorAssembler,
};
use crate::src::builtins::builtins_descriptors::{
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_105,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_114,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_54,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_59,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_62,
    BuiltinArrayIncludesInterfaceDescriptorParameterIndices_63,
};
use crate::src::builtins::copies::lib::source_location::SOURCE_LOCATION_IMPL_840_VALUE;
use crate::src::builtins::copies::src::codegen::tnode::{
    PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T, PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_MAP,
    PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_SET,
};
use crate::src::codegen::code_stub_assembler::{AllocationFlag, CodeStubAssembler};
use crate::src::codegen::define_code_stub_assembler_macros::bind_2;
use crate::src::codegen::tnode::{
    Int32T, IntPtrT, IntegralT, MACHINE_REPRESENTATION_OF_VALUE_3, MachineRepresentationOf, TNode, Word32T, WordT,
};
use crate::src::common::globals::{BranchHint, GotoHint};
use crate::src::compiler::code_assembler::{
    CodeAssembler, CodeAssemblerCheckedNode, CodeAssemblerLabel, CodeAssemblerLabelType, CodeAssemblerVariable,
    TypedCodeAssemblerVariable,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_collection::{JSCollection, JSMapIterator, JSSetIterator};
use crate::src::objects::js_collection_iterator::JSCollectionIterator;
use crate::src::objects::objects::Object;
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedHashTable};
use crate::src::objects::smi::Smi;
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionHeapObject};
use crate::src::roots::roots::RootIndex;
use rt::offset_of;

impl CollectionsBuiltinsAssembler {
    pub unsafe fn allocate_js_collection_iterator_js_map_iterator(
        this: *mut Self,
        context: TNode<Context>,
        map_index: i32,
        collection: TNode<HeapObject>,
    ) -> TNode<HeapObject> {
        let table = CodeStubAssembler::load_object_field(
            &raw mut (*this).base.base,
            collection,
            offset_of!(JSCollection, table) as i32,
        );
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let iterator_map =
            <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    map_index,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let iterator = CodeStubAssembler::allocate_in_new_space_i32(
            &raw mut (*this).base.base,
            JSCollectionIterator::HEADER_SIZE,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        CodeStubAssembler::store_map_no_write_barrier_map(&raw mut (*this).base.base, iterator, iterator_map);
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSMapIterator, base.base.base.base.properties_or_hash) as i32,
            RootIndex::EmptyFixedArray,
        );
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSMapIterator, base.base.base.elements) as i32,
            RootIndex::EmptyFixedArray,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSMapIterator, base.base.table) as i32,
            table,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSMapIterator, base.base.index) as i32,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 0),
        );
        iterator
    }

    pub unsafe fn allocate_js_collection_iterator_js_set_iterator(
        this: *mut Self,
        context: TNode<Context>,
        map_index: i32,
        collection: TNode<HeapObject>,
    ) -> TNode<HeapObject> {
        let table = CodeStubAssembler::load_object_field(
            &raw mut (*this).base.base,
            collection,
            offset_of!(JSCollection, table) as i32,
        );
        let native_context = CodeStubAssembler::load_native_context(&raw mut (*this).base.base, context);
        let iterator_map =
            <CodeAssemblerCheckedNode<Object, true>>::to_map_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                &raw mut (*this).base.base.base_code_assembler,
                TorqueGeneratedExportedMacrosAssembler::LoadContextElementNoCell_3(
                    &raw mut (*this).base.base.base_torque_generated_exported_macros_assembler,
                    TNode::<Context>::from_t_node_native_context(native_context),
                    map_index,
                ),
                rt::EMPTY.as_ptr(),
            ));
        let iterator = CodeStubAssembler::allocate_in_new_space_i32(
            &raw mut (*this).base.base,
            JSCollectionIterator::HEADER_SIZE,
            <Flags<AllocationFlag, u8>>::from_flag_allocation_flag(AllocationFlag::None),
        );
        CodeStubAssembler::store_map_no_write_barrier_map(&raw mut (*this).base.base, iterator, iterator_map);
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSSetIterator, base.base.base.base.properties_or_hash) as i32,
            RootIndex::EmptyFixedArray,
        );
        CodeStubAssembler::store_object_field_root(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSSetIterator, base.base.base.elements) as i32,
            RootIndex::EmptyFixedArray,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<Object, { MACHINE_REPRESENTATION_OF_VALUE_3 as u8 }>(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSSetIterator, base.base.table) as i32,
            table,
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*this).base.base,
            iterator,
            offset_of!(JSSetIterator, base.base.index) as i32,
            CodeAssembler::smi_constant_i32(&raw mut (*this).base.base.base_code_assembler, 0),
        );
        iterator
    }
}

impl MapConstructorAssembler {
    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_54,
    ) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base.base_code_assembler, index as i32)
    }
}

impl SetConstructorAssembler {
    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_59,
    ) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base.base_code_assembler, index as i32)
    }
}

impl CollectionsBuiltinsAssembler {
    pub unsafe fn transition_ordered_hash_map(
        this: *mut Self,
        table: TNode<OrderedHashMap>,
        index: TNode<IntPtrT>,
        update_in_transition: *const function_98,
    ) -> PairOrderedHashMap {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(index, &raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<OrderedHashMap>,
            var_table = TypedCodeAssemblerVariable::<OrderedHashMap>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_MAP as u8 },
            >(table, &raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            if_done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_transition = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_object(CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_ordered_hash_map(
                        TypedCodeAssemblerVariable::<OrderedHashMap>::value(var_table),
                    ),
                    OrderedHashTable::<OrderedHashMap, 2>::next_table_offset::<{ OrderedHashMap::PREFIX_SIZE }>(),
                )),
            )),
            if_done,
            if_transition,
            BranchHint::None,
        );
        bind_2!(this, if_transition);
        {
            rt::object!(
                loop_ = CodeAssemblerLabel::construct_with_vars(
                    &raw mut (*this).base.base.base_code_assembler,
                    initializer_list::<*mut CodeAssemblerVariable> {
                        __begin: &[var_table as *mut CodeAssemblerVariable, var_index as *mut CodeAssemblerVariable]
                            as *const [*mut CodeAssemblerVariable; 2]
                            as *const *mut CodeAssemblerVariable,
                        __size: 2
                    },
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                done_loop = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_);
            bind_2!(this, loop_);
            let current_table = TypedCodeAssemblerVariable::<OrderedHashMap>::value(var_table);
            let current_index = TypedCodeAssemblerVariable::<IntPtrT>::value(var_index);
            let next_table = CodeStubAssembler::load_object_field(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_ordered_hash_map(current_table),
                OrderedHashTable::<OrderedHashMap, 2>::next_table_offset::<{ OrderedHashMap::PREFIX_SIZE }>(),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::<UnionHeapObject>::from_t_node_object(next_table),
                )),
                done_loop,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<OrderedHashMap>::assign(
                var_table,
                <CodeAssemblerCheckedNode<Object, true>>::to_ordered_hash_map_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base.base_code_assembler,
                        next_table,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                var_index,
                CodeStubAssembler::smi_untag(
                    &raw mut (*this).base.base,
                    <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeAssembler::call_builtin::<OrderedHashMap, Smi, Object>(
                            &raw mut (*this).base.base.base_code_assembler,
                            builtin::OrderedHashTableHealIndex,
                            TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(
                                &raw mut (*this).base.base,
                            )),
                            current_table,
                            CodeStubAssembler::smi_tag(&raw mut (*this).base.base, current_index),
                        ),
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_);
            bind_2!(this, done_loop);
            // Update with the new {table} and {index}.
            function_98::call(
                update_in_transition,
                TypedCodeAssemblerVariable::<OrderedHashMap>::value(var_table),
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_done);
        }
        bind_2!(this, if_done);
        PairOrderedHashMap::with_u1(
            TypedCodeAssemblerVariable::<OrderedHashMap>::value(var_table),
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
        )
    }

    pub unsafe fn transition_ordered_hash_set(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        index: TNode<IntPtrT>,
        update_in_transition: *const function_99,
    ) -> PairOrderedHashSet {
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            var_index = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(index, &raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            TypedCodeAssemblerVariable<OrderedHashSet>,
            var_table = TypedCodeAssemblerVariable::<OrderedHashSet>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_ORDERED_HASH_SET as u8 },
            >(table, &raw mut (*this).base.base.base_code_assembler)
        );
        rt::object!(
            if_done = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_transition = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::Deferred
            )
        );
        CodeAssembler::branch_integral_t(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_object(CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_ordered_hash_set(
                        TypedCodeAssemblerVariable::<OrderedHashSet>::value(var_table),
                    ),
                    OrderedHashTable::<OrderedHashSet, 1>::next_table_offset::<{ OrderedHashSet::PREFIX_SIZE }>(),
                )),
            )),
            if_done,
            if_transition,
            BranchHint::None,
        );
        bind_2!(this, if_transition);
        {
            rt::object!(
                loop_ = CodeAssemblerLabel::construct_with_vars(
                    &raw mut (*this).base.base.base_code_assembler,
                    initializer_list::<*mut CodeAssemblerVariable> {
                        __begin: &[var_table as *mut CodeAssemblerVariable, var_index as *mut CodeAssemblerVariable]
                            as *const [*mut CodeAssemblerVariable; 2]
                            as *const *mut CodeAssemblerVariable,
                        __size: 2
                    },
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            rt::object!(
                done_loop = CodeAssemblerLabel::construct(
                    &raw mut (*this).base.base.base_code_assembler,
                    CodeAssemblerLabelType::NonDeferred
                )
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_);
            bind_2!(this, loop_);
            let current_table = TypedCodeAssemblerVariable::<OrderedHashSet>::value(var_table);
            let current_index = TypedCodeAssemblerVariable::<IntPtrT>::value(var_index);
            let next_table = CodeStubAssembler::load_object_field(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_ordered_hash_set(current_table),
                OrderedHashTable::<OrderedHashSet, 1>::next_table_offset::<{ OrderedHashSet::PREFIX_SIZE }>(),
            );
            CodeAssembler::goto_if(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                    &raw mut (*this).base.base,
                    TNode::<UnionHeapObject>::from_t_node_object(next_table),
                )),
                done_loop,
                GotoHint::None,
            );
            TypedCodeAssemblerVariable::<OrderedHashSet>::assign(
                var_table,
                <CodeAssemblerCheckedNode<Object, true>>::to_ordered_hash_set_t_node(
                    &mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base.base_code_assembler,
                        next_table,
                        rt::EMPTY.as_ptr(),
                    ),
                ),
            );
            TypedCodeAssemblerVariable::<IntPtrT>::assign(
                var_index,
                CodeStubAssembler::smi_untag(
                    &raw mut (*this).base.base,
                    <CodeAssemblerCheckedNode<Object, true>>::to_smi_t_node(&mut CodeAssembler::cast_t_node::<Object>(
                        &raw mut (*this).base.base.base_code_assembler,
                        CodeAssembler::call_builtin::<OrderedHashSet, Smi, Object>(
                            &raw mut (*this).base.base.base_code_assembler,
                            builtin::OrderedHashTableHealIndex,
                            TNode::<Object>::from_t_node_smi(CodeStubAssembler::no_context_constant(
                                &raw mut (*this).base.base,
                            )),
                            current_table,
                            CodeStubAssembler::smi_tag(&raw mut (*this).base.base, current_index),
                        ),
                        rt::EMPTY.as_ptr(),
                    )),
                ),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, loop_);
            bind_2!(this, done_loop);
            // Update with the new {table} and {index}.
            function_99::call(
                update_in_transition,
                TypedCodeAssemblerVariable::<OrderedHashSet>::value(var_table),
                TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
            );
            CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_done);
        }
        bind_2!(this, if_done);
        PairOrderedHashSet::with_u1(
            TypedCodeAssemblerVariable::<OrderedHashSet>::value(var_table),
            TypedCodeAssemblerVariable::<IntPtrT>::value(var_index),
        )
    }

    pub unsafe fn transition_and_update_js_map_iterator(
        this: *mut Self,
        iterator: TNode<JSMapIterator>,
    ) -> PairOrderedHashMap {
        rt::temp!(t, function_98);
        Self::transition_ordered_hash_map(
            this,
            <CodeAssemblerCheckedNode<Object, true>>::to_ordered_hash_map_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_js_map_iterator(iterator),
                    offset_of!(JSMapIterator, base.base.table) as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
            CodeStubAssembler::load_and_untag_positive_smi_object_field(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_map_iterator(iterator),
                offset_of!(JSMapIterator, base.base.index) as i32,
            ),
            {
                function_98::construct::<TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap>>(
                    t.p(),
                    TransitionAndUpdateClosure::<JSMapIterator, OrderedHashMap> {
                        this_: this,
                        iterator,
                        _of: std::marker::PhantomData,
                    },
                );
                t.live()
            },
        )
    }

    pub unsafe fn transition_and_update_js_set_iterator(
        this: *mut Self,
        iterator: TNode<JSSetIterator>,
    ) -> PairOrderedHashSet {
        rt::temp!(t, function_99);
        Self::transition_ordered_hash_set(
            this,
            <CodeAssemblerCheckedNode<Object, true>>::to_ordered_hash_set_t_node(&mut CodeAssembler::cast_t_node::<
                Object,
            >(
                &raw mut (*this).base.base.base_code_assembler,
                CodeStubAssembler::load_object_field(
                    &raw mut (*this).base.base,
                    TNode::<HeapObject>::from_t_node_js_set_iterator(iterator),
                    offset_of!(JSSetIterator, base.base.table) as i32,
                ),
                rt::EMPTY.as_ptr(),
            )),
            CodeStubAssembler::load_and_untag_positive_smi_object_field(
                &raw mut (*this).base.base,
                TNode::<HeapObject>::from_t_node_js_set_iterator(iterator),
                offset_of!(JSSetIterator, base.base.index) as i32,
            ),
            {
                function_99::construct::<TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet>>(
                    t.p(),
                    TransitionAndUpdateClosure::<JSSetIterator, OrderedHashSet> {
                        this_: this,
                        iterator,
                        _of: std::marker::PhantomData,
                    },
                );
                t.live()
            },
        )
    }
}

impl TransitionAndUpdateClosure<JSMapIterator, OrderedHashMap> {
    #[inline]
    pub unsafe fn call(this: *const Self, table: TNode<OrderedHashMap>, index: TNode<IntPtrT>) {
        // Update the {iterator} with the new state.
        CodeStubAssembler::store_object_field_object(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::from_t_node_js_map_iterator((*this).iterator),
            offset_of!(JSMapIterator, base.base.table) as i32,
            TNode::<Object>::from_t_node_ordered_hash_map(table),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::from_t_node_js_map_iterator((*this).iterator),
            offset_of!(JSMapIterator, base.base.index) as i32,
            CodeStubAssembler::smi_tag(&raw mut (*(*this).this_).base.base, index),
        );
    }
}

impl TransitionAndUpdateClosure<JSSetIterator, OrderedHashSet> {
    #[inline]
    pub unsafe fn call(this: *const Self, table: TNode<OrderedHashSet>, index: TNode<IntPtrT>) {
        // Update the {iterator} with the new state.
        CodeStubAssembler::store_object_field_object(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::from_t_node_js_set_iterator((*this).iterator),
            offset_of!(JSSetIterator, base.base.table) as i32,
            TNode::<Object>::from_t_node_ordered_hash_set(table),
        );
        CodeStubAssembler::store_object_field_no_write_barrier_i32::<
            Smi,
            { MachineRepresentationOf::<Smi>::VALUE as u8 },
        >(
            &raw mut (*(*this).this_).base.base,
            TNode::<HeapObject>::from_t_node_js_set_iterator((*this).iterator),
            offset_of!(JSSetIterator, base.base.index) as i32,
            CodeStubAssembler::smi_tag(&raw mut (*(*this).this_).base.base, index),
        );
    }
}

impl CollectionsBuiltinsAssembler {
    /// Helper function to store a new entry when constructing sets from sets.
    /// This is a helper function to add a new entry to an ordered hash table,
    /// when we are adding new entries from a Set.
    pub unsafe fn add_new_to_ordered_hash_table(
        this: *mut Self,
        table: TNode<OrderedHashSet>,
        normalised_key: TNode<UnionHeapNumberBigInt>,
        number_of_buckets: TNode<IntPtrT>,
        occupancy: TNode<IntPtrT>,
        store_at_new_entry: *const function_99,
    ) {
        rt::object!(
            if_key_smi = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_key_string = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_key_heap_number = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_key_bigint = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            if_key_other = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            call_store = CodeAssemblerLabel::construct(
                &raw mut (*this).base.base.base_code_assembler,
                CodeAssemblerLabelType::NonDeferred
            )
        );
        rt::object!(
            TypedCodeAssemblerVariable<IntPtrT>,
            hash = TypedCodeAssemblerVariable::<IntPtrT>::construct_with_initial_value::<
                { PHI_MACHINE_REPRESENTATION_OF_INT_PTR_T as u8 },
            >(
                CodeAssembler::int_ptr_constant(&raw mut (*this).base.base.base_code_assembler, 0),
                &raw mut (*this).base.base.base_code_assembler
            )
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::tagged_is_smi(
                &raw mut (*this).base.base,
                TNode::<UnionHeapObject>::from_t_node_js_any(normalised_key),
            )),
            if_key_smi,
            GotoHint::None,
        );
        let key_map = CodeStubAssembler::load_map(
            &raw mut (*this).base.base,
            <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                    &raw mut (*this).base.base.base_code_assembler,
                    normalised_key,
                    rt::EMPTY.as_ptr(),
                ),
            ),
        );
        let key_instance_type = CodeStubAssembler::load_map_instance_type(&raw mut (*this).base.base, key_map);
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_string_instance_type(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(key_instance_type),
            )),
            if_key_string,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_heap_number_map(
                &raw mut (*this).base.base,
                TNode::<Object>::from_t_node_map(key_map),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_840_VALUE.p() }),
            )),
            if_key_heap_number,
            GotoHint::None,
        );
        CodeAssembler::goto_if(
            &raw mut (*this).base.base.base_code_assembler,
            TNode::<IntegralT>::from_t_node(CodeStubAssembler::is_bigint_instance_type(
                &raw mut (*this).base.base,
                TNode::<Int32T>::from_t_node_uint16_t(key_instance_type),
            )),
            if_key_bigint,
            GotoHint::None,
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, if_key_other);
        bind_2!(this, if_key_other);
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            hash,
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(Self::get_hash(
                        this,
                        <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                                &raw mut (*this).base.base.base_code_assembler,
                                normalised_key,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    )),
                )),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, call_store);
        bind_2!(this, if_key_smi);
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            hash,
            CodeAssembler::change_int32_to_int_ptr(
                &raw mut (*this).base.base.base_code_assembler,
                Self::compute_unseeded_hash(
                    this,
                    CodeStubAssembler::smi_untag(
                        &raw mut (*this).base.base,
                        <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_smi_t_node(
                            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                                &raw mut (*this).base.base.base_code_assembler,
                                normalised_key,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    ),
                ),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, call_store);
        bind_2!(this, if_key_string);
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            hash,
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(CodeStubAssembler::load_name_hash_assume_computed(
                        &raw mut (*this).base.base,
                        <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_name_t_node(
                            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                                &raw mut (*this).base.base.base_code_assembler,
                                normalised_key,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    )),
                )),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, call_store);
        bind_2!(this, if_key_heap_number);
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            hash,
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(Self::get_hash(
                        this,
                        <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                                &raw mut (*this).base.base.base_code_assembler,
                                normalised_key,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    )),
                )),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, call_store);
        bind_2!(this, if_key_bigint);
        TypedCodeAssemblerVariable::<IntPtrT>::assign(
            hash,
            CodeAssembler::signed_word_t(
                &raw mut (*this).base.base.base_code_assembler,
                TNode::<WordT>::from_t_node_uint_ptr_t(CodeAssembler::change_uint32_to_word(
                    &raw mut (*this).base.base.base_code_assembler,
                    TNode::<Word32T>::from_t_node_uint32_t(Self::get_hash(
                        this,
                        <CodeAssemblerCheckedNode<UnionHeapNumberBigInt, true>>::to_heap_object_t_node(
                            &mut CodeAssembler::cast_t_node::<UnionHeapNumberBigInt>(
                                &raw mut (*this).base.base.base_code_assembler,
                                normalised_key,
                                rt::EMPTY.as_ptr(),
                            ),
                        ),
                    )),
                )),
            ),
        );
        CodeAssembler::goto(&raw mut (*this).base.base.base_code_assembler, call_store);
        bind_2!(this, call_store);
        Self::store_ordered_hash_table_new_entry::<
            OrderedHashSet,
            1,
            { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
            { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
        >(
            this,
            table,
            TypedCodeAssemblerVariable::<IntPtrT>::value(hash),
            number_of_buckets,
            occupancy,
            store_at_new_entry,
        );
    }
}

impl MapPrototypeForEachAssembler {
    /// https://tc39.es/ecma262/#sec-map.prototype.forEach
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_105,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-map.prototype.forEach
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_105,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-map.prototype.forEach
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base.base_code_assembler, index as i32)
    }
}

impl SetPrototypeForEachAssembler {
    /// https://tc39.es/ecma262/#sec-set.prototype.foreach
    #[inline]
    pub unsafe fn parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_114,
        loc: SourceLocation,
    ) -> TNode<Context> {
        // https://tc39.es/ecma262/#sec-set.prototype.foreach
        CodeAssembler::parameter_context(&raw mut (*this).base.base.base.base_code_assembler, index as i32, loc)
    }

    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_114,
    ) -> TNode<Int32T> {
        // https://tc39.es/ecma262/#sec-set.prototype.foreach
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base.base_code_assembler, index as i32)
    }
}

impl WeakMapConstructorAssembler {
    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_62,
    ) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base.base_code_assembler, index as i32)
    }
}

impl WeakSetConstructorAssembler {
    #[inline]
    pub unsafe fn unchecked_parameter(
        this: *mut Self,
        index: BuiltinArrayIncludesInterfaceDescriptorParameterIndices_63,
    ) -> TNode<Int32T> {
        CodeAssembler::unchecked_parameter::<Int32T>(&raw mut (*this).base.base.base.base_code_assembler, index as i32)
    }
}
