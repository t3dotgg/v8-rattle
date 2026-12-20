// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/static-roots-gen.cc, src/snapshot/static-roots-gen.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::fstream::ofstream;
use crate::lib::ios::{dec, hex, ios_base};
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::execution::isolate::Isolate;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, op_inc, root_index};
use crate::src::snapshot::copies::lib::__utility::pair::pair_const_u32_list_RootIndex;
use crate::src::snapshot::copies::lib::list::{__list_const_iterator_RootIndex_void_ptr, list_RootIndex, op_ne};
use crate::src::snapshot::copies::lib::map::{
    __map_const_iterator_fd23, map_u32_list_RootIndex, op_ne___map_const_iterator_fd23_ref,
};
use crate::src::snapshot::copies::lib::unordered_map::unordered_map_RootIndex_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticRootsTableGenImpl {
    pub sorted_roots_: map_u32_list_RootIndex,
    pub camel_names_: unordered_map_RootIndex_string,
}

impl rt::Destroy for StaticRootsTableGenImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut StaticRootsTableGenImpl) { StaticRootsTableGenImpl::dtor(this) }
}

impl StaticRootsTableGenImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_RootIndex_string::dtor(&raw mut (*this).camel_names_);
        map_u32_list_RootIndex::dtor(&raw mut (*this).sorted_roots_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        map_u32_list_RootIndex::ctor(&raw mut (*this).sorted_roots_);
        (*this).camel_names_ = unordered_map_RootIndex_string::new();
        // Collect all roots
        let ro_roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let mut pos: RootIndex = root_index::kFirstReadOnlyRoot;
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_undefined_value().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kUndefinedValue),
            c"UndefinedValue".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_the_hole_value().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kTheHoleValue),
            c"TheHoleValue".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_null_value().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kNullValue),
            c"NullValue".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_true_value().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kTrueValue),
            c"TrueValue".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_false_value().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kFalseValue),
            c"FalseValue".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_empty_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kempty_string),
            c"empty_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_prototype_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kprototype_string),
            c"prototype_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_name_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kname_string),
            c"name_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_length_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klength_string),
            c"length_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_byte_array_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kByteArrayMap),
            c"ByteArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_fixed_array_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kFixedArrayMap),
            c"FixedArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_fixed_cow_array_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kFixedCOWArrayMap),
            c"FixedCOWArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_fixed_double_array_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kFixedDoubleArrayMap,
            ),
            c"FixedDoubleArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_hash_table_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kHashTableMap),
            c"HashTableMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_symbol_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kSymbolMap),
            c"SymbolMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_seq_one_byte_string_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSeqOneByteStringMap,
            ),
            c"SeqOneByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_internalized_one_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kInternalizedOneByteStringMap,
            ),
            c"InternalizedOneByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_shared_function_info_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSharedFunctionInfoMap,
            ),
            c"SharedFunctionInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_cell_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kCellMap),
            c"CellMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_global_property_cell_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kGlobalPropertyCellMap,
            ),
            c"GlobalPropertyCellMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_heap_number_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kHeapNumberMap),
            c"HeapNumberMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_transition_array_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTransitionArrayMap,
            ),
            c"TransitionArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_property_array_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kPropertyArrayMap),
            c"PropertyArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_weak_fixed_array_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWeakFixedArrayMap,
            ),
            c"WeakFixedArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_empty_enum_cache().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kEmptyEnumCache),
            c"EmptyEnumCache".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_empty_scope_info().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kEmptyScopeInfo),
            c"EmptyScopeInfo".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_empty_property_array().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kEmptyPropertyArray,
            ),
            c"EmptyPropertyArray".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_empty_fixed_array().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kEmptyFixedArray),
            c"EmptyFixedArray".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_empty_descriptor_array().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kEmptyDescriptorArray,
            ),
            c"EmptyDescriptorArray".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_empty_weak_array_list().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kEmptyWeakArrayList,
            ),
            c"EmptyWeakArrayList".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_invalid_prototype_validity_cell().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kInvalidPrototypeValidityCell,
            ),
            c"InvalidPrototypeValidityCell".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_many_closures_cell().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kManyClosuresCell),
            c"ManyClosuresCell".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_arguments_marker().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kArgumentsMarker),
            c"ArgumentsMarker".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_exception().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kException),
            c"Exception".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_hash_table_hole_value().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kHashTableHoleValue,
            ),
            c"HashTableHoleValue".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_optimized_out().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kOptimizedOut),
            c"OptimizedOut".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_promise_hole_value().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kPromiseHoleValue),
            c"PromiseHoleValue".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_property_cell_hole_value().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kPropertyCellHoleValue,
            ),
            c"PropertyCellHoleValue".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_stale_register().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kStaleRegister),
            c"StaleRegister".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_termination_exception().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTerminationException,
            ),
            c"TerminationException".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_tdz_hole_value().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kTdzHoleValue),
            c"TdzHoleValue".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_uninitialized_value().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kUninitializedValue,
            ),
            c"UninitializedValue".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_meta_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kMetaMap),
            c"MetaMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_weak_homomorphic_fixed_array_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWeakHomomorphicFixedArrayMap,
            ),
            c"WeakHomomorphicFixedArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_free_space_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kFreeSpaceMap),
            c"FreeSpaceMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_one_pointer_filler_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kOnePointerFillerMap,
            ),
            c"OnePointerFillerMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_two_pointer_filler_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTwoPointerFillerMap,
            ),
            c"TwoPointerFillerMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_accessor_info_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kAccessorInfoMap),
            c"AccessorInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_array_list_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kArrayListMap),
            c"ArrayListMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_bigint_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kBigIntMap),
            c"BigIntMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_closure_feedback_cell_array_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kClosureFeedbackCellArrayMap,
            ),
            c"ClosureFeedbackCellArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_context_cell_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kContextCellMap),
            c"ContextCellMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_coverage_info_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kCoverageInfoMap),
            c"CoverageInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_dictionary_template_info_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kDictionaryTemplateInfoMap,
            ),
            c"DictionaryTemplateInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_double_string_cache_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kDoubleStringCacheMap,
            ),
            c"DoubleStringCacheMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_feedback_metadata_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kFeedbackMetadataArrayMap,
            ),
            c"FeedbackMetadataArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_feedback_vector_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kFeedbackVectorMap,
            ),
            c"FeedbackVectorMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_foreign_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kForeignMap),
            c"ForeignMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_hash_seed_wrapper_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kHashSeedWrapperMap,
            ),
            c"HashSeedWrapperMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_function_template_info_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kFunctionTemplateInfoMap,
            ),
            c"FunctionTemplateInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_global_dictionary_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kGlobalDictionaryMap,
            ),
            c"GlobalDictionaryMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_interceptor_info_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kInterceptorInfoMap,
            ),
            c"InterceptorInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_many_closures_cell_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kManyClosuresCellMap,
            ),
            c"ManyClosuresCellMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_mega_dom_handler_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kMegaDomHandlerMap,
            ),
            c"MegaDomHandlerMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_module_info_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kModuleInfoMap),
            c"ModuleInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_name_dictionary_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kNameDictionaryMap,
            ),
            c"NameDictionaryMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_name_to_index_hash_table_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kNameToIndexHashTableMap,
            ),
            c"NameToIndexHashTableMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_no_closures_cell_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kNoClosuresCellMap,
            ),
            c"NoClosuresCellMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_number_dictionary_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kNumberDictionaryMap,
            ),
            c"NumberDictionaryMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_object_boilerplate_description_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kObjectBoilerplateDescriptionMap,
            ),
            c"ObjectBoilerplateDescriptionMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_object_template_info_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kObjectTemplateInfoMap,
            ),
            c"ObjectTemplateInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_one_closure_cell_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kOneClosureCellMap,
            ),
            c"OneClosureCellMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ordered_hash_map_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kOrderedHashMapMap,
            ),
            c"OrderedHashMapMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ordered_hash_set_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kOrderedHashSetMap,
            ),
            c"OrderedHashSetMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_ordered_name_dictionary_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kOrderedNameDictionaryMap,
            ),
            c"OrderedNameDictionaryMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_preparse_data_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kPreparseDataMap),
            c"PreparseDataMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_regexp_match_info_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kRegExpMatchInfoMap,
            ),
            c"RegExpMatchInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_registered_symbol_table_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kRegisteredSymbolTableMap,
            ),
            c"RegisteredSymbolTableMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_scope_info_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kScopeInfoMap),
            c"ScopeInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_script_context_table_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kScriptContextTableMap,
            ),
            c"ScriptContextTableMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_sloppy_arguments_elements_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSloppyArgumentsElementsMap,
            ),
            c"SloppyArgumentsElementsMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_simple_name_dictionary_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSimpleNameDictionaryMap,
            ),
            c"SimpleNameDictionaryMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_simple_number_dictionary_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSimpleNumberDictionaryMap,
            ),
            c"SimpleNumberDictionaryMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_small_ordered_hash_map_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSmallOrderedHashMapMap,
            ),
            c"SmallOrderedHashMapMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_small_ordered_hash_set_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSmallOrderedHashSetMap,
            ),
            c"SmallOrderedHashSetMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_small_ordered_name_dictionary_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSmallOrderedNameDictionaryMap,
            ),
            c"SmallOrderedNameDictionaryMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_source_text_module_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSourceTextModuleMap,
            ),
            c"SourceTextModuleMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_swiss_name_dictionary_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSwissNameDictionaryMap,
            ),
            c"SwissNameDictionaryMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_synthetic_module_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSyntheticModuleMap,
            ),
            c"SyntheticModuleMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_wasm_func_ref_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kWasmFuncRefMap),
            c"WasmFuncRefMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_wasm_null_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kWasmNullMap),
            c"WasmNullMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_wasm_resume_data_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWasmResumeDataMap,
            ),
            c"WasmResumeDataMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_wasm_continuation_object_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWasmContinuationObjectMap,
            ),
            c"WasmContinuationObjectMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_wasm_stack_object_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWasmStackObjectMap,
            ),
            c"WasmStackObjectMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_wasm_type_info_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kWasmTypeInfoMap),
            c"WasmTypeInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_weak_array_list_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kWeakArrayListMap),
            c"WeakArrayListMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ephemeron_hash_table_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kEphemeronHashTableMap,
            ),
            c"EphemeronHashTableMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_embedder_data_array_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kEmbedderDataArrayMap,
            ),
            c"EmbedderDataArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_weak_cell_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kWeakCellMap),
            c"WeakCellMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_uninitialized_heap_number_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kUninitializedHeapNumberMap,
            ),
            c"UninitializedHeapNumberMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_atom_regexp_data_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kAtomRegExpDataMap,
            ),
            c"AtomRegExpDataMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_code_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kCodeMap),
            c"CodeMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_debug_info_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kDebugInfoMap),
            c"DebugInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_instruction_stream_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kInstructionStreamMap,
            ),
            c"InstructionStreamMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_interpreter_data_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kInterpreterDataMap,
            ),
            c"InterpreterDataMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ir_regexp_data_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kIrRegExpDataMap),
            c"IrRegExpDataMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_protected_fixed_array_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kProtectedFixedArrayMap,
            ),
            c"ProtectedFixedArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_protected_weak_fixed_array_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kProtectedWeakFixedArrayMap,
            ),
            c"ProtectedWeakFixedArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_regexp_data_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kRegExpDataMap),
            c"RegExpDataMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_shared_function_info_wrapper_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSharedFunctionInfoWrapperMap,
            ),
            c"SharedFunctionInfoWrapperMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_trusted_foreign_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTrustedForeignMap,
            ),
            c"TrustedForeignMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_trusted_weak_fixed_array_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTrustedWeakFixedArrayMap,
            ),
            c"TrustedWeakFixedArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_wasm_capi_function_data_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWasmCapiFunctionDataMap,
            ),
            c"WasmCapiFunctionDataMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_wasm_dispatch_table_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWasmDispatchTableMap,
            ),
            c"WasmDispatchTableMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_wasm_dispatch_table_for_imports_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWasmDispatchTableForImportsMap,
            ),
            c"WasmDispatchTableForImportsMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_wasm_exported_function_data_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWasmExportedFunctionDataMap,
            ),
            c"WasmExportedFunctionDataMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_wasm_import_data_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWasmImportDataMap,
            ),
            c"WasmImportDataMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_wasm_internal_function_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWasmInternalFunctionMap,
            ),
            c"WasmInternalFunctionMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_wasm_suspender_object_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWasmSuspenderObjectMap,
            ),
            c"WasmSuspenderObjectMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_wasm_trusted_instance_data_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWasmTrustedInstanceDataMap,
            ),
            c"WasmTrustedInstanceDataMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_bytecode_array_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kBytecodeArrayMap),
            c"BytecodeArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_trusted_byte_array_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTrustedByteArrayMap,
            ),
            c"TrustedByteArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_trusted_fixed_array_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTrustedFixedArrayMap,
            ),
            c"TrustedFixedArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_uncompiled_data_without_preparse_data_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kUncompiledDataWithoutPreparseDataMap,
            ),
            c"UncompiledDataWithoutPreparseDataMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_uncompiled_data_with_preparse_data_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kUncompiledDataWithPreparseDataMap,
            ),
            c"UncompiledDataWithPreparseDataMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_uncompiled_data_without_preparse_data_with_job_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kUncompiledDataWithoutPreparseDataWithJobMap,
            ),
            c"UncompiledDataWithoutPreparseDataWithJobMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_uncompiled_data_with_preparse_data_and_job_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kUncompiledDataWithPreparseDataAndJobMap,
            ),
            c"UncompiledDataWithPreparseDataAndJobMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_seq_two_byte_string_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSeqTwoByteStringMap,
            ),
            c"SeqTwoByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_cons_two_byte_string_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kConsTwoByteStringMap,
            ),
            c"ConsTwoByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_cons_one_byte_string_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kConsOneByteStringMap,
            ),
            c"ConsOneByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_thin_two_byte_string_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kThinTwoByteStringMap,
            ),
            c"ThinTwoByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_thin_one_byte_string_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kThinOneByteStringMap,
            ),
            c"ThinOneByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_sliced_two_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSlicedTwoByteStringMap,
            ),
            c"SlicedTwoByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_sliced_one_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSlicedOneByteStringMap,
            ),
            c"SlicedOneByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_external_two_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kExternalTwoByteStringMap,
            ),
            c"ExternalTwoByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_external_one_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kExternalOneByteStringMap,
            ),
            c"ExternalOneByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_internalized_two_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kInternalizedTwoByteStringMap,
            ),
            c"InternalizedTwoByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_external_internalized_two_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kExternalInternalizedTwoByteStringMap,
            ),
            c"ExternalInternalizedTwoByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_external_internalized_one_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kExternalInternalizedOneByteStringMap,
            ),
            c"ExternalInternalizedOneByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_uncached_external_internalized_two_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kUncachedExternalInternalizedTwoByteStringMap,
            ),
            c"UncachedExternalInternalizedTwoByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_uncached_external_internalized_one_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kUncachedExternalInternalizedOneByteStringMap,
            ),
            c"UncachedExternalInternalizedOneByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_uncached_external_two_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kUncachedExternalTwoByteStringMap,
            ),
            c"UncachedExternalTwoByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_uncached_external_one_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kUncachedExternalOneByteStringMap,
            ),
            c"UncachedExternalOneByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_shared_seq_one_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSharedSeqOneByteStringMap,
            ),
            c"SharedSeqOneByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_shared_seq_two_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSharedSeqTwoByteStringMap,
            ),
            c"SharedSeqTwoByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_shared_external_one_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSharedExternalOneByteStringMap,
            ),
            c"SharedExternalOneByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_shared_external_two_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSharedExternalTwoByteStringMap,
            ),
            c"SharedExternalTwoByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_shared_uncached_external_one_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSharedUncachedExternalOneByteStringMap,
            ),
            c"SharedUncachedExternalOneByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_shared_uncached_external_two_byte_string_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSharedUncachedExternalTwoByteStringMap,
            ),
            c"SharedUncachedExternalTwoByteStringMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_undefined_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kUndefinedMap),
            c"UndefinedMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_null_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kNullMap),
            c"NullMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_boolean_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kBooleanMap),
            c"BooleanMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_hole_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kHoleMap),
            c"HoleMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_descriptor_array_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kDescriptorArrayMap,
            ),
            c"DescriptorArrayMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_on_heap_basic_block_profiler_data_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kOnHeapBasicBlockProfilerDataMap,
            ),
            c"OnHeapBasicBlockProfilerDataMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_turbofan_bitset_type_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTurbofanBitsetTypeMap,
            ),
            c"TurbofanBitsetTypeMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_turbofan_union_type_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTurbofanUnionTypeMap,
            ),
            c"TurbofanUnionTypeMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_turbofan_range_type_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTurbofanRangeTypeMap,
            ),
            c"TurbofanRangeTypeMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_turbofan_heap_constant_type_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTurbofanHeapConstantTypeMap,
            ),
            c"TurbofanHeapConstantTypeMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_turbofan_other_number_constant_type_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTurbofanOtherNumberConstantTypeMap,
            ),
            c"TurbofanOtherNumberConstantTypeMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_turboshaft_word32range_type_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTurboshaftWord32RangeTypeMap,
            ),
            c"TurboshaftWord32RangeTypeMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_turboshaft_word32set_type_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTurboshaftWord32SetTypeMap,
            ),
            c"TurboshaftWord32SetTypeMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_turboshaft_word64range_type_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTurboshaftWord64RangeTypeMap,
            ),
            c"TurboshaftWord64RangeTypeMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_turboshaft_word64set_type_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTurboshaftWord64SetTypeMap,
            ),
            c"TurboshaftWord64SetTypeMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_turboshaft_float64range_type_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTurboshaftFloat64RangeTypeMap,
            ),
            c"TurboshaftFloat64RangeTypeMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_turboshaft_float64set_type_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTurboshaftFloat64SetTypeMap,
            ),
            c"TurboshaftFloat64SetTypeMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_sort_state_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kSortStateMap),
            c"SortStateMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_wasm_fast_api_call_data_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWasmFastApiCallDataMap,
            ),
            c"WasmFastApiCallDataMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_wasm_string_view_iter_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWasmStringViewIterMap,
            ),
            c"WasmStringViewIterMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_empty_byte_array().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kEmptyByteArray),
            c"EmptyByteArray".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_empty_object_boilerplate_description().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kEmptyObjectBoilerplateDescription,
            ),
            c"EmptyObjectBoilerplateDescription".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_empty_array_boilerplate_description().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kEmptyArrayBoilerplateDescription,
            ),
            c"EmptyArrayBoilerplateDescription".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_empty_closure_feedback_cell_array().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kEmptyClosureFeedbackCellArray,
            ),
            c"EmptyClosureFeedbackCellArray".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_empty_slow_element_dictionary().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kEmptySlowElementDictionary,
            ),
            c"EmptySlowElementDictionary".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_empty_ordered_hash_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kEmptyOrderedHashMap,
            ),
            c"EmptyOrderedHashMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_empty_ordered_hash_set().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kEmptyOrderedHashSet,
            ),
            c"EmptyOrderedHashSet".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_empty_feedback_metadata().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kEmptyFeedbackMetadata,
            ),
            c"EmptyFeedbackMetadata".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_empty_property_dictionary().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kEmptyPropertyDictionary,
            ),
            c"EmptyPropertyDictionary".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_empty_ordered_property_dictionary().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kEmptyOrderedPropertyDictionary,
            ),
            c"EmptyOrderedPropertyDictionary".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_empty_swiss_property_dictionary().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kEmptySwissPropertyDictionary,
            ),
            c"EmptySwissPropertyDictionary".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_noop_named_interceptor_info().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kNoOpNamedInterceptorInfo,
            ),
            c"NoOpNamedInterceptorInfo".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_noop_indexed_interceptor_info().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kNoOpIndexedInterceptorInfo,
            ),
            c"NoOpIndexedInterceptorInfo".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_empty_array_list().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kEmptyArrayList),
            c"EmptyArrayList".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_empty_weak_fixed_array().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kEmptyWeakFixedArray,
            ),
            c"EmptyWeakFixedArray".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_nan_value().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kNanValue),
            c"NanValue".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_undefined_nan_value().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kUndefinedNanValue,
            ),
            c"UndefinedNanValue".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_hole_nan_value().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kHoleNanValue),
            c"HoleNanValue".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_infinity_value().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kInfinityValue),
            c"InfinityValue".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_minus_zero_value().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kMinusZeroValue),
            c"MinusZeroValue".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_minus_infinity_value().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kMinusInfinityValue,
            ),
            c"MinusInfinityValue".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_max_safe_integer().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kMaxSafeInteger),
            c"MaxSafeInteger".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_max_uint_32().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kMaxUInt32),
            c"MaxUInt32".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_smi_min_value().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kSmiMinValue),
            c"SmiMinValue".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_smi_max_value_plus_one().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSmiMaxValuePlusOne,
            ),
            c"SmiMaxValuePlusOne".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_self_reference_marker().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSelfReferenceMarker,
            ),
            c"SelfReferenceMarker".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_basic_block_counters_marker().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kBasicBlockCountersMarker,
            ),
            c"BasicBlockCountersMarker".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_global_this_binding_scope_info().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kGlobalThisBindingScopeInfo,
            ),
            c"GlobalThisBindingScopeInfo".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_empty_function_scope_info().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kEmptyFunctionScopeInfo,
            ),
            c"EmptyFunctionScopeInfo".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_native_scope_info().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kNativeScopeInfo),
            c"NativeScopeInfo".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_shadow_realm_scope_info().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kShadowRealmScopeInfo,
            ),
            c"ShadowRealmScopeInfo".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_empty_symbol_table().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kEmptySymbolTable),
            c"EmptySymbolTable".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_undefined_context_cell().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kUndefinedContextCell,
            ),
            c"UndefinedContextCell".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_hash_seed().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kHashSeed),
            c"HashSeed".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_preallocated_number_string_table().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kPreallocatedNumberStringTable,
            ),
            c"PreallocatedNumberStringTable".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_wasm_null().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kWasmNull),
            c"WasmNull".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_enumerable_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kenumerable_string,
            ),
            c"enumerable_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_configurable_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kconfigurable_string,
            ),
            c"configurable_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_value_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kvalue_string),
            c"value_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_writable_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kwritable_string),
            c"writable_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_adoptText_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kadoptText_string),
            c"adoptText_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_approximatelySign_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kapproximatelySign_string,
            ),
            c"approximatelySign_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_baseName_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kbaseName_string),
            c"baseName_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_accounting_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kaccounting_string,
            ),
            c"accounting_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_breakType_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kbreakType_string),
            c"breakType_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_calendars_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcalendars_string),
            c"calendars_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_cardinal_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcardinal_string),
            c"cardinal_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_caseFirst_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcaseFirst_string),
            c"caseFirst_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ceil_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kceil_string),
            c"ceil_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_compare_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcompare_string),
            c"compare_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_collation_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcollation_string),
            c"collation_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_collations_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kcollations_string,
            ),
            c"collations_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_compact_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcompact_string),
            c"compact_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_compactDisplay_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kcompactDisplay_string,
            ),
            c"compactDisplay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_currency_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcurrency_string),
            c"currency_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_currencyDisplay_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kcurrencyDisplay_string,
            ),
            c"currencyDisplay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_currencySign_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kcurrencySign_string,
            ),
            c"currencySign_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dateStyle_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdateStyle_string),
            c"dateStyle_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dateTimeField_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdateTimeField_string,
            ),
            c"dateTimeField_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dayPeriod_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdayPeriod_string),
            c"dayPeriod_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_daysDisplay_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdaysDisplay_string,
            ),
            c"daysDisplay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_decimal_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdecimal_string),
            c"decimal_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dialect_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdialect_string),
            c"dialect_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_digital_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdigital_string),
            c"digital_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_endRange_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kendRange_string),
            c"endRange_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_engineering_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kengineering_string,
            ),
            c"engineering_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_exceptZero_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kexceptZero_string,
            ),
            c"exceptZero_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_expand_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kexpand_string),
            c"expand_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_exponentInteger_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kexponentInteger_string,
            ),
            c"exponentInteger_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_exponentMinusSign_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kexponentMinusSign_string,
            ),
            c"exponentMinusSign_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_exponentSeparator_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kexponentSeparator_string,
            ),
            c"exponentSeparator_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_fallback_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kfallback_string),
            c"fallback_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_first_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kfirst_string),
            c"first_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_firstDay_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kfirstDay_string),
            c"firstDay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_firstDayOfWeek_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kfirstDayOfWeek_string,
            ),
            c"firstDayOfWeek_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_floor_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kfloor_string),
            c"floor_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_format_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kformat_string),
            c"format_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_formatMatcher_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kformatMatcher_string,
            ),
            c"formatMatcher_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_fraction_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kfraction_string),
            c"fraction_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_fractionalDigits_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kfractionalDigits_string,
            ),
            c"fractionalDigits_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_fractionalSecond_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kfractionalSecond_string,
            ),
            c"fractionalSecond_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_full_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kfull_string),
            c"full_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_granularity_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kgranularity_string,
            ),
            c"granularity_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_grapheme_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kgrapheme_string),
            c"grapheme_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_group_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kgroup_string),
            c"group_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_h11_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kh11_string),
            c"h11_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_h12_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kh12_string),
            c"h12_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_h23_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kh23_string),
            c"h23_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_h24_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kh24_string),
            c"h24_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_halfCeil_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::khalfCeil_string),
            c"halfCeil_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_halfEven_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::khalfEven_string),
            c"halfEven_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_halfExpand_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::khalfExpand_string,
            ),
            c"halfExpand_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_halfFloor_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::khalfFloor_string),
            c"halfFloor_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_halfTrunc_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::khalfTrunc_string),
            c"halfTrunc_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_hour12_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::khour12_string),
            c"hour12_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_hourCycle_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::khourCycle_string),
            c"hourCycle_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_hourCycles_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::khourCycles_string,
            ),
            c"hourCycles_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_hoursDisplay_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::khoursDisplay_string,
            ),
            c"hoursDisplay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ideo_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kideo_string),
            c"ideo_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ignorePunctuation_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kignorePunctuation_string,
            ),
            c"ignorePunctuation_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Invalid_Date_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kInvalid_Date_string,
            ),
            c"Invalid_Date_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_integer_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kinteger_string),
            c"integer_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_isWordLike_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kisWordLike_string,
            ),
            c"isWordLike_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_kana_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kkana_string),
            c"kana_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_language_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klanguage_string),
            c"language_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_languageDisplay_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::klanguageDisplay_string,
            ),
            c"languageDisplay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_lessPrecision_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::klessPrecision_string,
            ),
            c"lessPrecision_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_letter_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kletter_string),
            c"letter_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_list_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klist_string),
            c"list_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_literal_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kliteral_string),
            c"literal_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_locale_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klocale_string),
            c"locale_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_localeMatcher_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::klocaleMatcher_string,
            ),
            c"localeMatcher_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_loose_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kloose_string),
            c"loose_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_lower_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klower_string),
            c"lower_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ltr_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kltr_string),
            c"ltr_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_maximumFractionDigits_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kmaximumFractionDigits_string,
            ),
            c"maximumFractionDigits_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_maximumSignificantDigits_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kmaximumSignificantDigits_string,
            ),
            c"maximumSignificantDigits_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_microsecondsDisplay_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kmicrosecondsDisplay_string,
            ),
            c"microsecondsDisplay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_millisecondsDisplay_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kmillisecondsDisplay_string,
            ),
            c"millisecondsDisplay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_min2_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kmin2_string),
            c"min2_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_minimalDays_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kminimalDays_string,
            ),
            c"minimalDays_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_minimumFractionDigits_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kminimumFractionDigits_string,
            ),
            c"minimumFractionDigits_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_minimumIntegerDigits_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kminimumIntegerDigits_string,
            ),
            c"minimumIntegerDigits_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_minimumSignificantDigits_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kminimumSignificantDigits_string,
            ),
            c"minimumSignificantDigits_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_minus_0().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kminus_0),
            c"minus_0".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_minusSign_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kminusSign_string),
            c"minusSign_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_minutesDisplay_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kminutesDisplay_string,
            ),
            c"minutesDisplay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_monthsDisplay_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kmonthsDisplay_string,
            ),
            c"monthsDisplay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_morePrecision_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kmorePrecision_string,
            ),
            c"morePrecision_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_nan_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::knan_string),
            c"nan_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_nanosecondsDisplay_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::knanosecondsDisplay_string,
            ),
            c"nanosecondsDisplay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_narrowSymbol_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::knarrowSymbol_string,
            ),
            c"narrowSymbol_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_negative_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::knegative_string),
            c"negative_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_never_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::knever_string),
            c"never_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_none_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::knone_string),
            c"none_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_notation_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::knotation_string),
            c"notation_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_normal_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::knormal_string),
            c"normal_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_numberingSystem_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::knumberingSystem_string,
            ),
            c"numberingSystem_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_numberingSystems_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::knumberingSystems_string,
            ),
            c"numberingSystems_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_numeric_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::knumeric_string),
            c"numeric_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ordinal_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kordinal_string),
            c"ordinal_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_percentSign_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kpercentSign_string,
            ),
            c"percentSign_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_plusSign_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kplusSign_string),
            c"plusSign_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_quarter_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kquarter_string),
            c"quarter_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_region_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kregion_string),
            c"region_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_relatedYear_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::krelatedYear_string,
            ),
            c"relatedYear_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_roundingPriority_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kroundingPriority_string,
            ),
            c"roundingPriority_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_rtl_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::krtl_string),
            c"rtl_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_scientific_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kscientific_string,
            ),
            c"scientific_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_secondsDisplay_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::ksecondsDisplay_string,
            ),
            c"secondsDisplay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_segment_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ksegment_string),
            c"segment_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_SegmentIterator_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSegmentIterator_string,
            ),
            c"SegmentIterator_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Segments_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kSegments_string),
            c"Segments_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_sensitivity_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::ksensitivity_string,
            ),
            c"sensitivity_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_sep_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ksep_string),
            c"sep_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_shared_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kshared_string),
            c"shared_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_signDisplay_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::ksignDisplay_string,
            ),
            c"signDisplay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_standard_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kstandard_string),
            c"standard_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_startRange_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kstartRange_string,
            ),
            c"startRange_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_strict_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kstrict_string),
            c"strict_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_stripIfInteger_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kstripIfInteger_string,
            ),
            c"stripIfInteger_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_style_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kstyle_string),
            c"style_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_term_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kterm_string),
            c"term_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_textInfo_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ktextInfo_string),
            c"textInfo_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_timeStyle_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ktimeStyle_string),
            c"timeStyle_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_timeZones_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ktimeZones_string),
            c"timeZones_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_trailingZeroDisplay_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::ktrailingZeroDisplay_string,
            ),
            c"trailingZeroDisplay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_trunc_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ktrunc_string),
            c"trunc_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_two_digit_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ktwo_digit_string),
            c"two_digit_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_type_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ktype_string),
            c"type_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_unknown_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kunknown_string),
            c"unknown_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_upper_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kupper_string),
            c"upper_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_usage_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kusage_string),
            c"usage_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_useGrouping_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kuseGrouping_string,
            ),
            c"useGrouping_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_unitDisplay_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kunitDisplay_string,
            ),
            c"unitDisplay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_variants_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kvariants_string),
            c"variants_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_weekday_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kweekday_string),
            c"weekday_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_weekend_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kweekend_string),
            c"weekend_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_weeksDisplay_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kweeksDisplay_string,
            ),
            c"weeksDisplay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_weekInfo_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kweekInfo_string),
            c"weekInfo_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_yearName_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kyearName_string),
            c"yearName_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_yearsDisplay_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kyearsDisplay_string,
            ),
            c"yearsDisplay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_nul_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_nul_string),
            c"ascii_nul_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_soh_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_soh_string),
            c"ascii_soh_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_stx_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_stx_string),
            c"ascii_stx_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_etx_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_etx_string),
            c"ascii_etx_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_eot_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_eot_string),
            c"ascii_eot_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_enq_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_enq_string),
            c"ascii_enq_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_ack_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_ack_string),
            c"ascii_ack_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_bel_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_bel_string),
            c"ascii_bel_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_bs_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_bs_string),
            c"ascii_bs_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_ht_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_ht_string),
            c"ascii_ht_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_lf_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_lf_string),
            c"ascii_lf_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_vt_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_vt_string),
            c"ascii_vt_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_ff_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_ff_string),
            c"ascii_ff_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_cr_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_cr_string),
            c"ascii_cr_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_so_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_so_string),
            c"ascii_so_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_si_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_si_string),
            c"ascii_si_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_dle_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_dle_string),
            c"ascii_dle_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_dc1_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_dc1_string),
            c"ascii_dc1_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_dc2_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_dc2_string),
            c"ascii_dc2_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_dc3_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_dc3_string),
            c"ascii_dc3_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_dc4_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_dc4_string),
            c"ascii_dc4_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_nak_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_nak_string),
            c"ascii_nak_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_syn_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_syn_string),
            c"ascii_syn_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_etb_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_etb_string),
            c"ascii_etb_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_can_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_can_string),
            c"ascii_can_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_em_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_em_string),
            c"ascii_em_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_sub_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_sub_string),
            c"ascii_sub_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_esc_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_esc_string),
            c"ascii_esc_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_fs_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_fs_string),
            c"ascii_fs_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_gs_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_gs_string),
            c"ascii_gs_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_rs_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_rs_string),
            c"ascii_rs_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_us_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_us_string),
            c"ascii_us_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_space_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kspace_string),
            c"space_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_exclamation_mark_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kexclamation_mark_string,
            ),
            c"exclamation_mark_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_double_quotes_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdouble_quotes_string,
            ),
            c"double_quotes_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_hash_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::khash_string),
            c"hash_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dollar_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdollar_string),
            c"dollar_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_percent_sign_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kpercent_sign_string,
            ),
            c"percent_sign_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ampersand_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kampersand_string),
            c"ampersand_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_single_quote_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::ksingle_quote_string,
            ),
            c"single_quote_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_open_parenthesis_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kopen_parenthesis_string,
            ),
            c"open_parenthesis_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_close_parenthesis_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kclose_parenthesis_string,
            ),
            c"close_parenthesis_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_asterisk_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kasterisk_string),
            c"asterisk_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_plus_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kplus_string),
            c"plus_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_comma_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcomma_string),
            c"comma_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_minus_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kminus_string),
            c"minus_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dot_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdot_string),
            c"dot_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_slash_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kslash_string),
            c"slash_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_zero_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kzero_string),
            c"zero_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_one_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kone_string),
            c"one_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_two_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ktwo_string),
            c"two_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_three_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kthree_string),
            c"three_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_four_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kfour_string),
            c"four_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_five_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kfive_string),
            c"five_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_six_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ksix_string),
            c"six_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_seven_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kseven_string),
            c"seven_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_eight_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::keight_string),
            c"eight_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_nine_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::knine_string),
            c"nine_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_colon_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcolon_string),
            c"colon_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_semicolon_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ksemicolon_string),
            c"semicolon_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_less_than_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kless_than_string),
            c"less_than_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_equals_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kequals_string),
            c"equals_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_greater_than_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kgreater_than_string,
            ),
            c"greater_than_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_question_mark_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kquestion_mark_string,
            ),
            c"question_mark_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_at_sign_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kat_sign_string),
            c"at_sign_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_A_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kA_string),
            c"A_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_B_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kB_string),
            c"B_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_C_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kC_string),
            c"C_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_D_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kD_string),
            c"D_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_E_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kE_string),
            c"E_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_F_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kF_string),
            c"F_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_G_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kG_string),
            c"G_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_H_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kH_string),
            c"H_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_I_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kI_string),
            c"I_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_J_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kJ_string),
            c"J_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_K_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kK_string),
            c"K_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_L_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kL_string),
            c"L_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_M_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kM_string),
            c"M_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_N_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kN_string),
            c"N_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_O_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kO_string),
            c"O_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_P_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kP_string),
            c"P_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Q_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kQ_string),
            c"Q_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_R_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kR_string),
            c"R_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_S_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kS_string),
            c"S_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_T_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kT_string),
            c"T_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_U_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kU_string),
            c"U_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_V_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kV_string),
            c"V_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_W_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kW_string),
            c"W_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_X_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kX_string),
            c"X_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Y_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kY_string),
            c"Y_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Z_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kZ_string),
            c"Z_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_open_bracket_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kopen_bracket_string,
            ),
            c"open_bracket_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_backslash_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kbackslash_string),
            c"backslash_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_close_bracket_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kclose_bracket_string,
            ),
            c"close_bracket_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_caret_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcaret_string),
            c"caret_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_underscore_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kunderscore_string,
            ),
            c"underscore_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_backtick_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kbacktick_string),
            c"backtick_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_a_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ka_string),
            c"a_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_b_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kb_string),
            c"b_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_c_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kc_string),
            c"c_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_d_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kd_string),
            c"d_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_e_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ke_string),
            c"e_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_f_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kf_string),
            c"f_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_g_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kg_string),
            c"g_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_h_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kh_string),
            c"h_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_i_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ki_string),
            c"i_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_j_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kj_string),
            c"j_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_k_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kk_string),
            c"k_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_l_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kl_string),
            c"l_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_m_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::km_string),
            c"m_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_n_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kn_string),
            c"n_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_o_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ko_string),
            c"o_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_p_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kp_string),
            c"p_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_q_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kq_string),
            c"q_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_r_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kr_string),
            c"r_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_s_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ks_string),
            c"s_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_t_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kt_string),
            c"t_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_u_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ku_string),
            c"u_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_v_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kv_string),
            c"v_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_w_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kw_string),
            c"w_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_x_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kx_string),
            c"x_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_y_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ky_string),
            c"y_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_z_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kz_string),
            c"z_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_open_brace_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kopen_brace_string,
            ),
            c"open_brace_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_pipe_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kpipe_string),
            c"pipe_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_close_brace_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kclose_brace_string,
            ),
            c"close_brace_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_tilde_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ktilde_string),
            c"tilde_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ascii_del_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kascii_del_string),
            c"ascii_del_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_80_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_80_string),
            c"latin1_80_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_81_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_81_string),
            c"latin1_81_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_82_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_82_string),
            c"latin1_82_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_83_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_83_string),
            c"latin1_83_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_84_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_84_string),
            c"latin1_84_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_85_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_85_string),
            c"latin1_85_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_86_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_86_string),
            c"latin1_86_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_87_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_87_string),
            c"latin1_87_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_88_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_88_string),
            c"latin1_88_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_89_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_89_string),
            c"latin1_89_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_8a_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_8a_string),
            c"latin1_8a_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_8b_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_8b_string),
            c"latin1_8b_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_8c_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_8c_string),
            c"latin1_8c_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_8d_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_8d_string),
            c"latin1_8d_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_8e_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_8e_string),
            c"latin1_8e_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_8f_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_8f_string),
            c"latin1_8f_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_90_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_90_string),
            c"latin1_90_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_91_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_91_string),
            c"latin1_91_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_92_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_92_string),
            c"latin1_92_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_93_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_93_string),
            c"latin1_93_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_94_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_94_string),
            c"latin1_94_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_95_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_95_string),
            c"latin1_95_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_96_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_96_string),
            c"latin1_96_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_97_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_97_string),
            c"latin1_97_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_98_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_98_string),
            c"latin1_98_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_99_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_99_string),
            c"latin1_99_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_9a_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_9a_string),
            c"latin1_9a_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_9b_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_9b_string),
            c"latin1_9b_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_9c_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_9c_string),
            c"latin1_9c_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_9d_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_9d_string),
            c"latin1_9d_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_9e_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_9e_string),
            c"latin1_9e_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_9f_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_9f_string),
            c"latin1_9f_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_a0_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_a0_string),
            c"latin1_a0_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_a1_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_a1_string),
            c"latin1_a1_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_a2_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_a2_string),
            c"latin1_a2_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_a3_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_a3_string),
            c"latin1_a3_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_a4_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_a4_string),
            c"latin1_a4_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_a5_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_a5_string),
            c"latin1_a5_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_a6_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_a6_string),
            c"latin1_a6_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_a7_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_a7_string),
            c"latin1_a7_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_a8_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_a8_string),
            c"latin1_a8_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_a9_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_a9_string),
            c"latin1_a9_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_aa_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_aa_string),
            c"latin1_aa_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_ab_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_ab_string),
            c"latin1_ab_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_ac_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_ac_string),
            c"latin1_ac_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_ad_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_ad_string),
            c"latin1_ad_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_ae_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_ae_string),
            c"latin1_ae_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_af_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_af_string),
            c"latin1_af_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_b0_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_b0_string),
            c"latin1_b0_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_b1_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_b1_string),
            c"latin1_b1_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_b2_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_b2_string),
            c"latin1_b2_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_b3_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_b3_string),
            c"latin1_b3_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_b4_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_b4_string),
            c"latin1_b4_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_b5_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_b5_string),
            c"latin1_b5_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_b6_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_b6_string),
            c"latin1_b6_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_b7_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_b7_string),
            c"latin1_b7_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_b8_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_b8_string),
            c"latin1_b8_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_b9_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_b9_string),
            c"latin1_b9_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_ba_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_ba_string),
            c"latin1_ba_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_bb_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_bb_string),
            c"latin1_bb_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_bc_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_bc_string),
            c"latin1_bc_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_bd_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_bd_string),
            c"latin1_bd_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_be_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_be_string),
            c"latin1_be_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_bf_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_bf_string),
            c"latin1_bf_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_c0_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_c0_string),
            c"latin1_c0_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_c1_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_c1_string),
            c"latin1_c1_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_c2_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_c2_string),
            c"latin1_c2_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_c3_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_c3_string),
            c"latin1_c3_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_c4_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_c4_string),
            c"latin1_c4_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_c5_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_c5_string),
            c"latin1_c5_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_c6_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_c6_string),
            c"latin1_c6_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_c7_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_c7_string),
            c"latin1_c7_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_c8_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_c8_string),
            c"latin1_c8_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_c9_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_c9_string),
            c"latin1_c9_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_ca_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_ca_string),
            c"latin1_ca_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_cb_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_cb_string),
            c"latin1_cb_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_cc_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_cc_string),
            c"latin1_cc_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_cd_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_cd_string),
            c"latin1_cd_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_ce_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_ce_string),
            c"latin1_ce_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_cf_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_cf_string),
            c"latin1_cf_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_d0_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_d0_string),
            c"latin1_d0_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_d1_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_d1_string),
            c"latin1_d1_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_d2_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_d2_string),
            c"latin1_d2_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_d3_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_d3_string),
            c"latin1_d3_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_d4_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_d4_string),
            c"latin1_d4_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_d5_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_d5_string),
            c"latin1_d5_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_d6_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_d6_string),
            c"latin1_d6_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_d7_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_d7_string),
            c"latin1_d7_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_d8_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_d8_string),
            c"latin1_d8_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_d9_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_d9_string),
            c"latin1_d9_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_da_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_da_string),
            c"latin1_da_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_db_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_db_string),
            c"latin1_db_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_dc_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_dc_string),
            c"latin1_dc_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_dd_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_dd_string),
            c"latin1_dd_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_de_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_de_string),
            c"latin1_de_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_df_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_df_string),
            c"latin1_df_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_e0_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_e0_string),
            c"latin1_e0_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_e1_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_e1_string),
            c"latin1_e1_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_e2_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_e2_string),
            c"latin1_e2_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_e3_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_e3_string),
            c"latin1_e3_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_e4_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_e4_string),
            c"latin1_e4_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_e5_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_e5_string),
            c"latin1_e5_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_e6_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_e6_string),
            c"latin1_e6_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_e7_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_e7_string),
            c"latin1_e7_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_e8_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_e8_string),
            c"latin1_e8_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_e9_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_e9_string),
            c"latin1_e9_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_ea_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_ea_string),
            c"latin1_ea_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_eb_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_eb_string),
            c"latin1_eb_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_ec_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_ec_string),
            c"latin1_ec_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_ed_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_ed_string),
            c"latin1_ed_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_ee_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_ee_string),
            c"latin1_ee_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_ef_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_ef_string),
            c"latin1_ef_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_f0_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_f0_string),
            c"latin1_f0_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_f1_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_f1_string),
            c"latin1_f1_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_f2_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_f2_string),
            c"latin1_f2_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_f3_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_f3_string),
            c"latin1_f3_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_f4_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_f4_string),
            c"latin1_f4_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_f5_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_f5_string),
            c"latin1_f5_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_f6_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_f6_string),
            c"latin1_f6_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_f7_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_f7_string),
            c"latin1_f7_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_f8_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_f8_string),
            c"latin1_f8_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_f9_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_f9_string),
            c"latin1_f9_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_fa_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_fa_string),
            c"latin1_fa_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_fb_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_fb_string),
            c"latin1_fb_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_fc_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_fc_string),
            c"latin1_fc_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_fd_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_fd_string),
            c"latin1_fd_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_fe_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_fe_string),
            c"latin1_fe_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_latin1_ff_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klatin1_ff_string),
            c"latin1_ff_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_add_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kadd_string),
            c"add_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_AggregateError_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kAggregateError_string,
            ),
            c"AggregateError_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_alphabet_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kalphabet_string),
            c"alphabet_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_always_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kalways_string),
            c"always_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_anonymous_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kanonymous_string),
            c"anonymous_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_apply_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kapply_string),
            c"apply_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Arguments_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kArguments_string),
            c"Arguments_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_arguments_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::karguments_string),
            c"arguments_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_arguments_to_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::karguments_to_string,
            ),
            c"arguments_to_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Array_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kArray_string),
            c"Array_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_array_to_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::karray_to_string),
            c"array_to_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ArrayBuffer_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kArrayBuffer_string,
            ),
            c"ArrayBuffer_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ArrayIterator_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kArrayIterator_string,
            ),
            c"ArrayIterator_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_as_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kas_string),
            c"as_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_assert_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kassert_string),
            c"assert_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_async_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kasync_string),
            c"async_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_auto_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kauto_string),
            c"auto_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_BigInt64Array_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kBigInt64Array_string,
            ),
            c"BigInt64Array_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_BigInt_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kBigInt_string),
            c"BigInt_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_bigint_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kbigint_string),
            c"bigint_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_BigUint64Array_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kBigUint64Array_string,
            ),
            c"BigUint64Array_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_bind_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kbind_string),
            c"bind_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_blank_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kblank_string),
            c"blank_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Boolean_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kBoolean_string),
            c"Boolean_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_boolean_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kboolean_string),
            c"boolean_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_boolean_to_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kboolean_to_string,
            ),
            c"boolean_to_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_bound__string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kbound__string),
            c"bound__string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_buffer_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kbuffer_string),
            c"buffer_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_byte_length_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kbyte_length_string,
            ),
            c"byte_length_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_byte_offset_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kbyte_offset_string,
            ),
            c"byte_offset_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_calendar_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcalendar_string),
            c"calendar_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_calendarId_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kcalendarId_string,
            ),
            c"calendarId_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_calendarName_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kcalendarName_string,
            ),
            c"calendarName_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_callee_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcallee_string),
            c"callee_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_caller_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcaller_string),
            c"caller_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_cause_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcause_string),
            c"cause_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_character_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcharacter_string),
            c"character_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_code_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcode_string),
            c"code_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_column_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcolumn_string),
            c"column_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_CompileError_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kCompileError_string,
            ),
            c"CompileError_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_computed_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcomputed_string),
            c"computed_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_conjunction_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kconjunction_string,
            ),
            c"conjunction_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_console_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kconsole_string),
            c"console_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_constrain_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kconstrain_string),
            c"constrain_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_construct_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kconstruct_string),
            c"construct_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_current_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kcurrent_string),
            c"current_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Date_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kDate_string),
            c"Date_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_date_to_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdate_to_string),
            c"date_to_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dateAdd_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdateAdd_string),
            c"dateAdd_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dateFromFields_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdateFromFields_string,
            ),
            c"dateFromFields_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dateUntil_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdateUntil_string),
            c"dateUntil_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_day_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kday_string),
            c"day_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dayOfWeek_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdayOfWeek_string),
            c"dayOfWeek_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dayOfYear_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdayOfYear_string),
            c"dayOfYear_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_days_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdays_string),
            c"days_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_daysInMonth_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdaysInMonth_string,
            ),
            c"daysInMonth_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_daysInWeek_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdaysInWeek_string,
            ),
            c"daysInWeek_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_daysInYear_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdaysInYear_string,
            ),
            c"daysInYear_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_default_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdefault_string),
            c"default_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_defer_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdefer_string),
            c"defer_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Deferred_Module_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kDeferred_Module_string,
            ),
            c"Deferred_Module_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_defineProperty_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdefineProperty_string,
            ),
            c"defineProperty_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_deleteProperty_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdeleteProperty_string,
            ),
            c"deleteProperty_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_detached_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdetached_string),
            c"detached_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_direction_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdirection_string),
            c"direction_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_disambiguation_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdisambiguation_string,
            ),
            c"disambiguation_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_disjunction_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdisjunction_string,
            ),
            c"disjunction_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_disposed_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdisposed_string),
            c"disposed_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_done_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdone_string),
            c"done_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dot_brand_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdot_brand_string),
            c"dot_brand_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dot_catch_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdot_catch_string),
            c"dot_catch_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dot_default_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdot_default_string,
            ),
            c"dot_default_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dot_for_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdot_for_string),
            c"dot_for_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_dot_generator_object_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdot_generator_object_string,
            ),
            c"dot_generator_object_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dot_home_object_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdot_home_object_string,
            ),
            c"dot_home_object_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dot_new_target_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdot_new_target_string,
            ),
            c"dot_new_target_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dot_repl_result_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdot_repl_result_string,
            ),
            c"dot_repl_result_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dot_result_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdot_result_string,
            ),
            c"dot_result_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_dot_static_home_object_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdot_static_home_object_string,
            ),
            c"dot_static_home_object_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dot_switch_tag_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdot_switch_tag_string,
            ),
            c"dot_switch_tag_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dot_this_function_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kdot_this_function_string,
            ),
            c"dot_this_function_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dotAll_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdotAll_string),
            c"dotAll_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_element_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kelement_string),
            c"element_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_epochMilliseconds_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kepochMilliseconds_string,
            ),
            c"epochMilliseconds_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_epochNanoseconds_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kepochNanoseconds_string,
            ),
            c"epochNanoseconds_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_era_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kera_string),
            c"era_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_eraYear_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::keraYear_string),
            c"eraYear_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Error_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kError_string),
            c"Error_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_error_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kerror_string),
            c"error_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_error_to_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kerror_to_string),
            c"error_to_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_errors_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kerrors_string),
            c"errors_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_eval_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::keval_string),
            c"eval_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_EvalError_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kEvalError_string),
            c"EvalError_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_exception_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kexception_string),
            c"exception_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_exec_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kexec_string),
            c"exec_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_false_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kfalse_string),
            c"false_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_fields_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kfields_string),
            c"fields_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_FinalizationRegistry_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kFinalizationRegistry_string,
            ),
            c"FinalizationRegistry_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_flags_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kflags_string),
            c"flags_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Float16Array_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kFloat16Array_string,
            ),
            c"Float16Array_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Float32Array_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kFloat32Array_string,
            ),
            c"Float32Array_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Float64Array_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kFloat64Array_string,
            ),
            c"Float64Array_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_fractionalSecondDigits_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kfractionalSecondDigits_string,
            ),
            c"fractionalSecondDigits_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_from_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kfrom_string),
            c"from_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_function_native_code_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kfunction_native_code_string,
            ),
            c"function_native_code_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_Function_prototype_apply_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kFunction_prototype_apply_string,
            ),
            c"Function_prototype_apply_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_Function_prototype_call_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kFunction_prototype_call_string,
            ),
            c"Function_prototype_call_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Function_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kFunction_string),
            c"Function_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_function_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kfunction_string),
            c"function_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_function_to_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kfunction_to_string,
            ),
            c"function_to_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Generator_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kGenerator_string),
            c"Generator_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_get_space_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kget_space_string),
            c"get_space_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_get_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kget_string),
            c"get_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_getOffsetNanosecondsFor_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kgetOffsetNanosecondsFor_string,
            ),
            c"getOffsetNanosecondsFor_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_getOwnPropertyDescriptor_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kgetOwnPropertyDescriptor_string,
            ),
            c"getOwnPropertyDescriptor_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_getPossibleInstantsFor_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kgetPossibleInstantsFor_string,
            ),
            c"getPossibleInstantsFor_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_getPrototypeOf_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kgetPrototypeOf_string,
            ),
            c"getPrototypeOf_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_getTimeZoneTransition_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kgetTimeZoneTransition_string,
            ),
            c"getTimeZoneTransition_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_global_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kglobal_string),
            c"global_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_globalThis_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kglobalThis_string,
            ),
            c"globalThis_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_groups_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kgroups_string),
            c"groups_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_growable_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kgrowable_string),
            c"growable_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_has_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::khas_string),
            c"has_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_hasIndices_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::khasIndices_string,
            ),
            c"hasIndices_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_hour_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::khour_string),
            c"hour_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_hours_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::khours_string),
            c"hours_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_hoursInDay_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::khoursInDay_string,
            ),
            c"hoursInDay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_id_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kid_string),
            c"id_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ignoreCase_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kignoreCase_string,
            ),
            c"ignoreCase_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_illegal_access_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::killegal_access_string,
            ),
            c"illegal_access_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_illegal_argument_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::killegal_argument_string,
            ),
            c"illegal_argument_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_immutable_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kimmutable_string),
            c"immutable_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_index_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kindex_string),
            c"index_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_indices_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kindices_string),
            c"indices_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Infinity_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kInfinity_string),
            c"Infinity_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_infinity_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kinfinity_string),
            c"infinity_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_inLeapYear_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kinLeapYear_string,
            ),
            c"inLeapYear_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_input_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kinput_string),
            c"input_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_instance_members_initializer_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kinstance_members_initializer_string,
            ),
            c"instance_members_initializer_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Int16Array_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kInt16Array_string,
            ),
            c"Int16Array_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Int32Array_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kInt32Array_string,
            ),
            c"Int32Array_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Int8Array_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kInt8Array_string),
            c"Int8Array_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_isExtensible_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kisExtensible_string,
            ),
            c"isExtensible_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_iso8601_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kiso8601_string),
            c"iso8601_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_isoDay_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kisoDay_string),
            c"isoDay_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_isoHour_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kisoHour_string),
            c"isoHour_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_isoMicrosecond_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kisoMicrosecond_string,
            ),
            c"isoMicrosecond_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_isoMillisecond_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kisoMillisecond_string,
            ),
            c"isoMillisecond_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_isoMinute_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kisoMinute_string),
            c"isoMinute_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_isoMonth_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kisoMonth_string),
            c"isoMonth_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_isoNanosecond_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kisoNanosecond_string,
            ),
            c"isoNanosecond_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_isoSecond_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kisoSecond_string),
            c"isoSecond_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_isoYear_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kisoYear_string),
            c"isoYear_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Iterator_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kIterator_string),
            c"Iterator_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_jsMemoryEstimate_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kjsMemoryEstimate_string,
            ),
            c"jsMemoryEstimate_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_jsMemoryRange_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kjsMemoryRange_string,
            ),
            c"jsMemoryRange_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_keys_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kkeys_string),
            c"keys_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_largestUnit_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::klargestUnit_string,
            ),
            c"largestUnit_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_last_chunk_handling_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::klast_chunk_handling_string,
            ),
            c"last_chunk_handling_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_lastIndex_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klastIndex_string),
            c"lastIndex_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_let_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klet_string),
            c"let_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_line_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kline_string),
            c"line_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_linear_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klinear_string),
            c"linear_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_LinkError_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kLinkError_string),
            c"LinkError_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_long_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::klong_string),
            c"long_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Map_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kMap_string),
            c"Map_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_MapIterator_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kMapIterator_string,
            ),
            c"MapIterator_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_max_byte_length_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kmax_byte_length_string,
            ),
            c"max_byte_length_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_medium_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kmedium_string),
            c"medium_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_mergeFields_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kmergeFields_string,
            ),
            c"mergeFields_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_message_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kmessage_string),
            c"message_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_meta_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kmeta_string),
            c"meta_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_microsecond_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kmicrosecond_string,
            ),
            c"microsecond_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_microseconds_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kmicroseconds_string,
            ),
            c"microseconds_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_millisecond_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kmillisecond_string,
            ),
            c"millisecond_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_milliseconds_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kmilliseconds_string,
            ),
            c"milliseconds_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_minus_Infinity_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kminus_Infinity_string,
            ),
            c"minus_Infinity_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_minute_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kminute_string),
            c"minute_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_minutes_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kminutes_string),
            c"minutes_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Module_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kModule_string),
            c"Module_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_month_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kmonth_string),
            c"month_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_monthCode_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kmonthCode_string),
            c"monthCode_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_monthDayFromFields_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kmonthDayFromFields_string,
            ),
            c"monthDayFromFields_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_months_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kmonths_string),
            c"months_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_monthsInYear_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kmonthsInYear_string,
            ),
            c"monthsInYear_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_multiline_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kmultiline_string),
            c"multiline_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_NaN_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kNaN_string),
            c"NaN_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_nanosecond_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::knanosecond_string,
            ),
            c"nanosecond_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_nanoseconds_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::knanoseconds_string,
            ),
            c"nanoseconds_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_narrow_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::knarrow_string),
            c"narrow_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_native_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::knative_string),
            c"native_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_NFC_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kNFC_string),
            c"NFC_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_NFD_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kNFD_string),
            c"NFD_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_NFKC_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kNFKC_string),
            c"NFKC_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_NFKD_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kNFKD_string),
            c"NFKD_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_not_equal_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::knot_equal_string),
            c"not_equal_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_null_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::knull_string),
            c"null_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_null_to_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::knull_to_string),
            c"null_to_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Number_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kNumber_string),
            c"Number_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_number_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::knumber_string),
            c"number_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_number_to_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::knumber_to_string),
            c"number_to_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Object_prototype_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kObject_prototype_string,
            ),
            c"Object_prototype_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Object_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kObject_string),
            c"Object_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_object_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kobject_string),
            c"object_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_object_to_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kobject_to_string),
            c"object_to_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_offset_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::koffset_string),
            c"offset_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_offsetNanoseconds_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::koffsetNanoseconds_string,
            ),
            c"offsetNanoseconds_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ok_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kok_string),
            c"ok_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_other_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kother_string),
            c"other_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_overflow_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::koverflow_string),
            c"overflow_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ownKeys_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kownKeys_string),
            c"ownKeys_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_percent_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kpercent_string),
            c"percent_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_plainDate_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kplainDate_string),
            c"plainDate_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_plainTime_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kplainTime_string),
            c"plainTime_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_position_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kposition_string),
            c"position_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_preventExtensions_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kpreventExtensions_string,
            ),
            c"preventExtensions_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_private_constructor_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kprivate_constructor_string,
            ),
            c"private_constructor_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Promise_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kPromise_string),
            c"Promise_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_promise_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kpromise_string),
            c"promise_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_proto_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kproto_string),
            c"proto_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_proxy_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kproxy_string),
            c"proxy_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Proxy_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kProxy_string),
            c"Proxy_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_query_colon_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kquery_colon_string,
            ),
            c"query_colon_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_RangeError_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kRangeError_string,
            ),
            c"RangeError_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_raw_json_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kraw_json_string),
            c"raw_json_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_raw_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kraw_string),
            c"raw_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_read_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kread_string),
            c"read_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ReferenceError_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kReferenceError_string,
            ),
            c"ReferenceError_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ReflectGet_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kReflectGet_string,
            ),
            c"ReflectGet_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ReflectHas_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kReflectHas_string,
            ),
            c"ReflectHas_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_RegExp_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kRegExp_string),
            c"RegExp_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_regexp_to_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kregexp_to_string),
            c"regexp_to_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_reject_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kreject_string),
            c"reject_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_relativeTo_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::krelativeTo_string,
            ),
            c"relativeTo_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_resizable_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kresizable_string),
            c"resizable_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_ResizableArrayBuffer_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kResizableArrayBuffer_string,
            ),
            c"ResizableArrayBuffer_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_return_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kreturn_string),
            c"return_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_revoke_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::krevoke_string),
            c"revoke_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_roundingIncrement_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kroundingIncrement_string,
            ),
            c"roundingIncrement_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_roundingMode_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kroundingMode_string,
            ),
            c"roundingMode_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_RuntimeError_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kRuntimeError_string,
            ),
            c"RuntimeError_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Script_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kScript_string),
            c"Script_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_script_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kscript_string),
            c"script_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_second_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ksecond_string),
            c"second_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_seconds_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kseconds_string),
            c"seconds_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_sentence_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ksentence_string),
            c"sentence_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_set_space_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kset_space_string),
            c"set_space_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Set_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kSet_string),
            c"Set_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_set_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kset_string),
            c"set_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_SetIterator_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSetIterator_string,
            ),
            c"SetIterator_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_setPrototypeOf_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::ksetPrototypeOf_string,
            ),
            c"setPrototypeOf_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_ShadowRealm_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kShadowRealm_string,
            ),
            c"ShadowRealm_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_SharedArrayBuffer_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSharedArrayBuffer_string,
            ),
            c"SharedArrayBuffer_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_short_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kshort_string),
            c"short_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_sign_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ksign_string),
            c"sign_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_size_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ksize_string),
            c"size_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_smallestUnit_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::ksmallestUnit_string,
            ),
            c"smallestUnit_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_source_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ksource_string),
            c"source_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_sourceText_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::ksourceText_string,
            ),
            c"sourceText_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_stack_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kstack_string),
            c"stack_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_stackTraceLimit_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kstackTraceLimit_string,
            ),
            c"stackTraceLimit_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_static_initializer_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kstatic_initializer_string,
            ),
            c"static_initializer_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_sticky_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ksticky_string),
            c"sticky_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_String_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kString_string),
            c"String_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_string_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kstring_string),
            c"string_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_string_to_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kstring_to_string),
            c"string_to_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_suppressed_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::ksuppressed_string,
            ),
            c"suppressed_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_SuppressedError_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSuppressedError_string,
            ),
            c"SuppressedError_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_SuspendError_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSuspendError_string,
            ),
            c"SuspendError_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Symbol_iterator_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSymbol_iterator_string,
            ),
            c"Symbol_iterator_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Symbol_match_all_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSymbol_match_all_string,
            ),
            c"Symbol_match_all_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Symbol_replace_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSymbol_replace_string,
            ),
            c"Symbol_replace_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_symbol_species_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::ksymbol_species_string,
            ),
            c"symbol_species_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Symbol_species_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSymbol_species_string,
            ),
            c"Symbol_species_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Symbol_split_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSymbol_split_string,
            ),
            c"Symbol_split_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Symbol_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kSymbol_string),
            c"Symbol_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_symbol_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ksymbol_string),
            c"symbol_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_SyntaxError_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSyntaxError_string,
            ),
            c"SyntaxError_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_target_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ktarget_string),
            c"target_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_this_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kthis_string),
            c"this_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_throw_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kthrow_string),
            c"throw_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_timed_out_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ktimed_out_string),
            c"timed_out_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_timeZone_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ktimeZone_string),
            c"timeZone_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_timeZoneId_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::ktimeZoneId_string,
            ),
            c"timeZoneId_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_timeZoneName_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::ktimeZoneName_string,
            ),
            c"timeZoneName_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_toJSON_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ktoJSON_string),
            c"toJSON_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_toString_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ktoString_string),
            c"toString_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_total_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ktotal_string),
            c"total_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_true_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ktrue_string),
            c"true_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_TypedArrayLength_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTypedArrayLength_string,
            ),
            c"TypedArrayLength_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_TypeError_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kTypeError_string),
            c"TypeError_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Uint16Array_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kUint16Array_string,
            ),
            c"Uint16Array_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Uint32Array_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kUint32Array_string,
            ),
            c"Uint32Array_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Uint8Array_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kUint8Array_string,
            ),
            c"Uint8Array_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_Uint8ClampedArray_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kUint8ClampedArray_string,
            ),
            c"Uint8ClampedArray_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_undefined_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kundefined_string),
            c"undefined_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_undefined_to_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kundefined_to_string,
            ),
            c"undefined_to_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_unicode_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kunicode_string),
            c"unicode_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_unicodeSets_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kunicodeSets_string,
            ),
            c"unicodeSets_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_unit_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kunit_string),
            c"unit_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_URIError_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kURIError_string),
            c"URIError_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_UTC_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kUTC_string),
            c"UTC_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_WeakMap_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kWeakMap_string),
            c"WeakMap_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_WeakRef_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kWeakRef_string),
            c"WeakRef_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_WeakSet_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kWeakSet_string),
            c"WeakSet_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_WebAssemblyException_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWebAssemblyException_string,
            ),
            c"WebAssemblyException_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_WebAssemblyModule_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWebAssemblyModule_string,
            ),
            c"WebAssemblyModule_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_week_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kweek_string),
            c"week_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_weekOfYear_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kweekOfYear_string,
            ),
            c"weekOfYear_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_weeks_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kweeks_string),
            c"weeks_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_with_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kwith_string),
            c"with_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_word_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kword_string),
            c"word_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_written_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kwritten_string),
            c"written_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_year_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kyear_string),
            c"year_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_yearMonthFromFields_string().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kyearMonthFromFields_string,
            ),
            c"yearMonthFromFields_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_yearOfWeek_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kyearOfWeek_string,
            ),
            c"yearOfWeek_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_years_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kyears_string),
            c"years_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_not_mapped_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::knot_mapped_symbol,
            ),
            c"not_mapped_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_uninitialized_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kuninitialized_symbol,
            ),
            c"uninitialized_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_megamorphic_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kmegamorphic_symbol,
            ),
            c"megamorphic_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_elements_transition_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kelements_transition_symbol,
            ),
            c"elements_transition_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_mega_dom_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kmega_dom_symbol),
            c"mega_dom_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_array_buffer_wasm_memory_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::karray_buffer_wasm_memory_symbol,
            ),
            c"array_buffer_wasm_memory_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_call_site_info_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kcall_site_info_symbol,
            ),
            c"call_site_info_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_class_fields_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kclass_fields_symbol,
            ),
            c"class_fields_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_class_positions_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kclass_positions_symbol,
            ),
            c"class_positions_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_detached_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdetached_symbol),
            c"detached_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_error_end_pos_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kerror_end_pos_symbol,
            ),
            c"error_end_pos_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_error_message_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kerror_message_symbol,
            ),
            c"error_message_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_error_script_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kerror_script_symbol,
            ),
            c"error_script_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_error_stack_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kerror_stack_symbol,
            ),
            c"error_stack_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_error_start_pos_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kerror_start_pos_symbol,
            ),
            c"error_start_pos_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_frozen_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kfrozen_symbol),
            c"frozen_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_interpreter_trampoline_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kinterpreter_trampoline_symbol,
            ),
            c"interpreter_trampoline_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_native_context_index_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::knative_context_index_symbol,
            ),
            c"native_context_index_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_nonextensible_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::knonextensible_symbol,
            ),
            c"nonextensible_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_promise_debug_message_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kpromise_debug_message_symbol,
            ),
            c"promise_debug_message_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_promise_forwarding_handler_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kpromise_forwarding_handler_symbol,
            ),
            c"promise_forwarding_handler_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_promise_handled_by_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kpromise_handled_by_symbol,
            ),
            c"promise_handled_by_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_promise_awaited_by_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kpromise_awaited_by_symbol,
            ),
            c"promise_awaited_by_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_regexp_result_regexp_input_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kregexp_result_regexp_input_symbol,
            ),
            c"regexp_result_regexp_input_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_regexp_result_regexp_last_index_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kregexp_result_regexp_last_index_symbol,
            ),
            c"regexp_result_regexp_last_index_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_sealed_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ksealed_symbol),
            c"sealed_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_template_literal_function_literal_id_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::ktemplate_literal_function_literal_id_symbol,
            ),
            c"template_literal_function_literal_id_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_template_literal_slot_id_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::ktemplate_literal_slot_id_symbol,
            ),
            c"template_literal_slot_id_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_wasm_cross_instance_call_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kwasm_cross_instance_call_symbol,
            ),
            c"wasm_cross_instance_call_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_wasm_exception_tag_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kwasm_exception_tag_symbol,
            ),
            c"wasm_exception_tag_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_wasm_exception_values_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kwasm_exception_values_symbol,
            ),
            c"wasm_exception_values_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_wasm_uncatchable_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kwasm_uncatchable_symbol,
            ),
            c"wasm_uncatchable_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_wasm_debug_proxy_cache_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kwasm_debug_proxy_cache_symbol,
            ),
            c"wasm_debug_proxy_cache_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_wasm_debug_proxy_names_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kwasm_debug_proxy_names_symbol,
            ),
            c"wasm_debug_proxy_names_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_async_iterator_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kasync_iterator_symbol,
            ),
            c"async_iterator_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_intl_fallback_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kintl_fallback_symbol,
            ),
            c"intl_fallback_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_match_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kmatch_symbol),
            c"match_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_search_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ksearch_symbol),
            c"search_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_unscopables_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kunscopables_symbol,
            ),
            c"unscopables_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_dispose_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kdispose_symbol),
            c"dispose_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_async_dispose_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kasync_dispose_symbol,
            ),
            c"async_dispose_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_has_instance_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::khas_instance_symbol,
            ),
            c"has_instance_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_to_string_tag_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kto_string_tag_symbol,
            ),
            c"to_string_tag_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_promise_fulfill_reaction_job_task_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kPromiseFulfillReactionJobTaskMap,
            ),
            c"PromiseFulfillReactionJobTaskMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_promise_reject_reaction_job_task_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kPromiseRejectReactionJobTaskMap,
            ),
            c"PromiseRejectReactionJobTaskMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_async_resume_task_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kAsyncResumeTaskMap,
            ),
            c"AsyncResumeTaskMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_callable_task_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kCallableTaskMap),
            c"CallableTaskMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_callback_task_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kCallbackTaskMap),
            c"CallbackTaskMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_promise_resolve_thenable_job_task_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kPromiseResolveThenableJobTaskMap,
            ),
            c"PromiseResolveThenableJobTaskMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_access_check_info_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kAccessCheckInfoMap,
            ),
            c"AccessCheckInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_accessor_pair_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kAccessorPairMap),
            c"AccessorPairMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_aliased_arguments_entry_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kAliasedArgumentsEntryMap,
            ),
            c"AliasedArgumentsEntryMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_array_boilerplate_description_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kArrayBoilerplateDescriptionMap,
            ),
            c"ArrayBoilerplateDescriptionMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_async_generator_request_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kAsyncGeneratorRequestMap,
            ),
            c"AsyncGeneratorRequestMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_break_point_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kBreakPointMap),
            c"BreakPointMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_break_point_info_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kBreakPointInfoMap,
            ),
            c"BreakPointInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_bytecode_wrapper_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kBytecodeWrapperMap,
            ),
            c"BytecodeWrapperMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_call_site_info_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kCallSiteInfoMap),
            c"CallSiteInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_class_boilerplate_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kClassBoilerplateMap,
            ),
            c"ClassBoilerplateMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_class_positions_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kClassPositionsMap,
            ),
            c"ClassPositionsMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_code_wrapper_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kCodeWrapperMap),
            c"CodeWrapperMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_debug_script_scope_info_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kDebugScriptScopeInfoMap,
            ),
            c"DebugScriptScopeInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_enum_cache_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kEnumCacheMap),
            c"EnumCacheMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_error_stack_data_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kErrorStackDataMap,
            ),
            c"ErrorStackDataMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_for_in_enumerator_holder_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kForInEnumeratorHolderMap,
            ),
            c"ForInEnumeratorHolderMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_function_template_rare_data_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kFunctionTemplateRareDataMap,
            ),
            c"FunctionTemplateRareDataMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_module_request_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kModuleRequestMap),
            c"ModuleRequestMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_promise_capability_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kPromiseCapabilityMap,
            ),
            c"PromiseCapabilityMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_promise_reaction_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kPromiseReactionMap,
            ),
            c"PromiseReactionMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_property_descriptor_object_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kPropertyDescriptorObjectMap,
            ),
            c"PropertyDescriptorObjectMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_prototype_info_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kPrototypeInfoMap),
            c"PrototypeInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_prototype_shared_closure_info_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kPrototypeSharedClosureInfoMap,
            ),
            c"PrototypeSharedClosureInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_regexp_boilerplate_description_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kRegExpBoilerplateDescriptionMap,
            ),
            c"RegExpBoilerplateDescriptionMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_regexp_data_wrapper_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kRegExpDataWrapperMap,
            ),
            c"RegExpDataWrapperMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_script_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kScriptMap),
            c"ScriptMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_script_or_module_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kScriptOrModuleMap,
            ),
            c"ScriptOrModuleMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_module_info_entry_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kSourceTextModuleInfoEntryMap,
            ),
            c"SourceTextModuleInfoEntryMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_stack_frame_info_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kStackFrameInfoMap,
            ),
            c"StackFrameInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_stack_trace_info_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kStackTraceInfoMap,
            ),
            c"StackTraceInfoMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_template_object_description_map().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kTemplateObjectDescriptionMap,
            ),
            c"TemplateObjectDescriptionMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_tuple2_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kTuple2Map),
            c"Tuple2Map".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_wasm_exception_tag_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kWasmExceptionTagMap,
            ),
            c"WasmExceptionTagMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_allocation_site_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kAllocationSiteMap,
            ),
            c"AllocationSiteMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_constructor_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kconstructor_string,
            ),
            c"constructor_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_next_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::knext_string),
            c"next_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_resolve_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kresolve_string),
            c"resolve_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_then_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kthen_string),
            c"then_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_valueOf_string().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kvalueOf_string),
            c"valueOf_string".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_iterator_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kiterator_symbol),
            c"iterator_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_match_all_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kmatch_all_symbol),
            c"match_all_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_replace_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kreplace_symbol),
            c"replace_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_species_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kspecies_symbol),
            c"species_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_split_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::ksplit_symbol),
            c"split_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_to_primitive_symbol().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kto_primitive_symbol,
            ),
            c"to_primitive_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(
            ro_roots.unchecked_is_concat_spreadable_symbol().base.base.base.ptr(),
        );
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kis_concat_spreadable_symbol,
            ),
            c"is_concat_spreadable_symbol".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_load_handler1_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kLoadHandler1Map),
            c"LoadHandler1Map".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_load_handler2_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kLoadHandler2Map),
            c"LoadHandler2Map".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_load_handler3_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kLoadHandler3Map),
            c"LoadHandler3Map".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_load_handler4_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kLoadHandler4Map),
            c"LoadHandler4Map".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_load_handler5_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kLoadHandler5Map),
            c"LoadHandler5Map".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_store_handler0_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kStoreHandler0Map),
            c"StoreHandler0Map".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_store_handler1_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kStoreHandler1Map),
            c"StoreHandler1Map".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_store_handler2_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kStoreHandler2Map),
            c"StoreHandler2Map".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_store_handler3_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kStoreHandler3Map),
            c"StoreHandler3Map".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_external_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(&raw mut (*this).camel_names_, &mut root_index::kExternalMap),
            c"ExternalMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr = V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_message_object_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kJSMessageObjectMap,
            ),
            c"JSMessageObjectMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_cpp_heap_external_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kCppHeapExternalMap,
            ),
            c"CppHeapExternalMap".as_ptr(),
        );
        op_inc(&raw mut pos);
        let ptr =
            V8HeapCompressionScheme::CompressObject(ro_roots.unchecked_cpp_gc_managed_base_map().base.base.base.ptr());
        list_RootIndex::push_back(
            map_u32_list_RootIndex::op_index(&raw mut (*this).sorted_roots_, &raw const ptr),
            &raw const pos,
        );
        string::op_assign_i8_ptr(
            unordered_map_RootIndex_string::op_index(
                &raw mut (*this).camel_names_,
                &mut root_index::kCppGCManagedBaseMap,
            ),
            c"CppGCManagedBaseMap".as_ptr(),
        );
        op_inc(&raw mut pos);
    }

    #[inline]
    pub unsafe fn sorted_roots(this: *mut Self) -> *const map_u32_list_RootIndex { &raw const (*this).sorted_roots_ }

    #[inline]
    pub unsafe fn camel_name(this: *mut Self, idx: RootIndex) -> *const string {
        unordered_map_RootIndex_string::at(&raw mut (*this).camel_names_, &raw const idx)
    }
}

impl StaticRootsTableGen {
    pub unsafe fn write(isolate: *mut Isolate, file: *const i8) {
        V8_Fatal(
            c"Check failed: %s.".as_ptr(),
            rt::va!(
                c"Re-generating the table of roots is only supported in builds with v8_enable_static_roots disabled"
                    .as_ptr()
            ),
        )
    }

    pub unsafe fn write_text(isolate: *mut Isolate, file: *const i8) {
        rt::check!(!file.is_null(), V8_Fatal, c"file");
        rt::large!(out, ofstream);
        ofstream::ctor_i8_ptr(out, file, ios_base::binary);
        let _out = rt::guard(out);
        let mut gen_ = rt::room!(StaticRootsTableGenImpl);
        StaticRootsTableGenImpl::ctor(&raw mut gen_, isolate);
        let _gen = rt::guard(&raw mut gen_);
        let range_1: *const map_u32_list_RootIndex = StaticRootsTableGenImpl::sorted_roots(&raw mut gen_);
        let mut begin_1 = map_u32_list_RootIndex::begin(range_1);
        let end_1 = map_u32_list_RootIndex::end(range_1);
        while op_ne___map_const_iterator_fd23_ref(begin_1, end_1) {
            let entry: *const pair_const_u32_list_RootIndex = __map_const_iterator_fd23::op_deref(&raw const begin_1);
            let ptr = (*entry).first;
            let roots: *const list_RootIndex = &raw const (*entry).second;
            let mut begin_2 = list_RootIndex::begin(roots);
            let end_2 = list_RootIndex::end(roots);
            while op_ne(begin_2, end_2) {
                let root = *begin_2.op_deref();
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::__Cr_op_shl_fn_912af(
                                ostream::op_shl_u32(
                                    ostream::__Cr_op_shl_fn_912af(
                                        op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"0x".as_ptr()),
                                        Some(hex),
                                    ),
                                    ptr,
                                ),
                                Some(dec),
                            ),
                            c" = k".as_ptr(),
                        ),
                        StaticRootsTableGenImpl::camel_name(&raw mut gen_, root),
                    ),
                    c"\n".as_ptr(),
                );
                __list_const_iterator_RootIndex_void_ptr::op_inc(&raw mut begin_2);
            }
            __map_const_iterator_fd23::op_inc(&raw mut begin_1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticRootsTableGen {
    pub _empty: u8,
}
