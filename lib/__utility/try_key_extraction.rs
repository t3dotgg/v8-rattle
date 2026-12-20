//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::copies::lib::__utility::priority_tag::__priority_tag_1;
use crate::lib::__functional::hash::{__Cr_hash_1c9ed, __Cr_hash_27b25};
use crate::lib::__functional::operations::{__Cr_equal_to_7c429, __Cr_less_755af, less_pair_string_ModuleType};
use crate::lib::__hash_table::{
    __Cr___hash_table_761e3, __Cr___hash_table_Builtin_9c68___emplace_unique_Builtin_ref_Lambda_792_81f3c,
    __Cr___hash_table_Builtin_9c68___emplace_unique_Builtin_ref_Lambda_841_c7de2,
    __Cr___hash_table___emplace_unique_Lambda_792_2493f, __Cr___hash_table___emplace_unique_Lambda_792_33a4d,
    __Cr___hash_table___emplace_unique_Lambda_792_3afdb, __Cr___hash_table___emplace_unique_Lambda_841_7a869,
    __Cr___hash_table___emplace_unique_Lambda_841_955df, __Cr___hash_table___emplace_unique_Lambda_841_b5cff,
    __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_d170b,
    __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_841_3a039, __hash_iterator,
    __hash_iterator___hash_node_i32_void_ptr_ptr, __hash_iterator___hash_node_usize_void_ptr_ptr, __hash_node,
    __hash_node_destructor, __hash_table_c338___emplace_unique_0c33_Lambda_792,
    __hash_table_c338___emplace_unique_0c33_Lambda_841, __hash_table_i32_hash_i32_f592,
    __hash_table_usize_hash_usize_091a,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{hash, shared_ptr};
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, __Cr_unique_ptr_3dab3, __Cr_unique_ptr_b539b};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__tree::{
    __Cr___tree_07227, __Cr___tree_16ad7, __Cr___tree___emplace_unique_Lambda_1078_ba33b,
    __Cr___tree___emplace_unique_Lambda_1078_ba457, __Cr___tree___emplace_unique_Lambda_1078_f72ff,
    __Cr___tree___emplace_unique_Lambda_1090_189bb, __Cr___tree___emplace_unique_Lambda_1090_9ee13,
    __Cr___tree___emplace_unique_Lambda_1090_a8267, __Cr___tree_node_51565, __Cr___tree_node_c55ed,
    __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1078,
    __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1090,
    __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1078,
    __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1090, __tree___insert_range_unique_Lambda_1186,
    __tree___insert_range_unique_Lambda_1202, __tree_ae29___emplace_unique_c497_Lambda_1078,
    __tree_ae29___emplace_unique_c497_Lambda_1090, __tree_const_iterator, __tree_iterator,
    __tree_iterator_Region_ptr_6d94, __tree_iterator_f3e2, __tree_iterator_u16_be7a, __tree_node_destructor,
    __tree_u16_less_u16_allocator_u16,
};
use crate::lib::__utility::pair::{pair, pair_ea30};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::map::__map_value_compare;
use crate::lib::string::{hash_string, string};
use crate::lib::tuple::{__Cr_get_T_1086_dd313, __Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::lib::unordered_map::{__Cr_unordered_map_1adad, __unordered_map_equal, __unordered_map_hasher};
use crate::opaque::{__hash_value_type, __value_type};
use crate::src::base::region_allocator::RegionAllocator_Region;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::selection::SelectorRegistry_Entry;
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::Binding;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::SourceId;
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::Global;
#[cfg(feature = "v8")]
use crate::lib::__functional::operations::less_pair_Node_ptr_usize;
#[cfg(feature = "v8")]
use crate::lib::__hash_table::{__Cr___hash_table_51e7d, __hash_table_485b};
#[cfg(feature = "v8")]
use crate::lib::__memory::allocator::allocator_02e6;
#[cfg(feature = "v8")]
use crate::lib::__tree::{
    __tree_22e9, __tree_3773, __tree_48ae, __tree_9fc5, __tree_iterator_02cb, __tree_iterator_1fab,
    __tree_iterator_42b5, __tree_iterator_8fad, __tree_iterator_914e,
};
#[cfg(feature = "v8")]
use crate::lib::__utility::pair::{pair_1fb2, pair_6a94, pair_const_Vector_const_u32_Tree_ptr};
#[cfg(feature = "v8")]
use crate::lib::__utility::priority_tag::__priority_tag_0;
#[cfg(feature = "v8")]
use crate::lib::map::{
    __map_value_compare_594b, __map_value_compare_Vector_const_u32_3f02, __map_value_compare_ZoneObject_ptr_b853,
    __map_value_compare_usize_a947,
};
#[cfg(feature = "v8")]
use crate::lib::unordered_map::{__unordered_map_equal_6fa2, __unordered_map_hasher_c9dc};
#[cfg(feature = "v8")]
use crate::opaque::{__value_type_Capture_ptr_ZoneList_i32_ptr, __value_type_Vector_const_u32_Tree_ptr};
#[cfg(feature = "v8")]
use crate::src::ast::ast_source_ranges::AstNodeSourceRanges;
#[cfg(feature = "v8")]
use crate::src::base::vector::base_Vector_02473;
#[cfg(feature = "v8")]
use crate::src::builtins::builtins::Builtin;
#[cfg(feature = "v8")]
use crate::src::codegen::machine_type::MachineRepresentation;
#[cfg(feature = "v8")]
use crate::src::common::code_memory_access::{
    ThreadIsolation_JitPage, ThreadIsolation_StlAllocator_pair_const_usize_JitPage_ptr,
};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
#[cfg(feature = "v8")]
use crate::src::compiler::backend::move_optimizer::MoveKey;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::register_allocator_verifier::{Assessment, OperandAsKeyLess};
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::HeapObjectRef;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTableKey;
#[cfg(feature = "v8")]
use crate::src::execution::futex_emulation::FutexWaitList_HeadAndTail;
#[cfg(feature = "v8")]
use crate::src::handles::handles::Handle;
#[cfg(feature = "v8")]
use crate::src::inspector::string_16::{String16, hash_String16};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::objects::objects::{Object_Hasher, Object_KeyEqualSafe};
#[cfg(feature = "v8")]
use crate::src::objects::tagged::Tagged_HeapObject;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::V8HeapExplorer_NativeContextTagInfo;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Capture, Tree};
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_parser::ParserImpl_CaptureNameLess;
#[cfg(feature = "v8")]
use crate::src::sandbox::segmented_table::SegmentedTable_Segment;
#[cfg(feature = "v8")]
use crate::src::zone::zone::ZoneObject;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::{ZoneAllocator, ZoneAllocator_2b9a, ZoneAllocator_62fd, ZoneAllocator_70c4};
#[cfg(feature = "v8")]
use crate::src::zone::zone_containers::ZoneVector;
#[cfg(feature = "v8")]
use crate::src::zone::zone_list::ZoneList;

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl___priority_tag_0_Lambda_Lambda_Vector_u32_ref_T<T: Copy>(
    p1: __priority_tag_0,
    p2: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type_Vector_const_u32_Tree_ptr,
        __map_value_compare_Vector_const_u32_3f02,
        ZoneAllocator<pair_const_Vector_const_u32_Tree_ptr>,
        base_Vector_02473<u32>,
        *mut T,
        __tree_48ae,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type_Vector_const_u32_Tree_ptr,
        __map_value_compare_Vector_const_u32_3f02,
        ZoneAllocator<pair_const_Vector_const_u32_Tree_ptr>,
        base_Vector_02473<u32>,
        *mut T,
        __tree_48ae,
    >,
    __args: *mut base_Vector_02473<u32>,
    __args_5: *mut *mut Tree,
) -> pair<__tree_iterator_8fad, bool> {
    __Cr___tree___emplace_unique_Lambda_1090_189bb::<
        __value_type_Vector_const_u32_Tree_ptr,
        __map_value_compare_Vector_const_u32_3f02,
        ZoneAllocator<pair_const_Vector_const_u32_Tree_ptr>,
        base_Vector_02473<u32>,
        *mut T,
        __tree_48ae,
    >::call_Vector_u32_ref(&raw const __without_key, __args, __args_5)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl___priority_tag_0_Lambda_Lambda_T_T_32<T: Copy, U: Copy>(
    p1: __priority_tag_0,
    p2: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<*mut ZoneObject, *mut AstNodeSourceRanges>,
        __map_value_compare_ZoneObject_ptr_b853,
        ZoneAllocator_70c4,
        *mut *mut T,
        *mut *mut U,
        __tree_3773,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<*mut ZoneObject, *mut AstNodeSourceRanges>,
        __map_value_compare_ZoneObject_ptr_b853,
        ZoneAllocator_70c4,
        *mut *mut T,
        *mut *mut U,
        __tree_3773,
    >,
    __args: *mut *mut T,
    __args_5: *mut *mut U,
) -> pair<__tree_iterator_914e, bool> {
    __Cr___tree___emplace_unique_Lambda_1090_189bb::<
        __value_type<*mut ZoneObject, *mut AstNodeSourceRanges>,
        __map_value_compare_ZoneObject_ptr_b853,
        ZoneAllocator_70c4,
        *mut *mut T,
        *mut *mut U,
        __tree_3773,
    >::call(&raw const __without_key, __args, __args_5)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_u16_ref<_Arg: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        u16,
        __Cr_less_755af<u16>,
        allocator<u16>,
        _Arg,
        __tree_u16_less_u16_allocator_u16,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        u16,
        __Cr_less_755af<u16>,
        allocator<u16>,
        _Arg,
        __tree_u16_less_u16_allocator_u16,
    >,
    __arg: *mut u16,
) -> pair<__tree_iterator_u16_be7a, bool> {
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        u16,
        __Cr_less_755af<u16>,
        allocator<u16>,
        _Arg,
        __tree_u16_less_u16_allocator_u16,
    >::__Cr_call_u16_ref_u16_ref_const_29f41(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "unittests")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_97ee5<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        *const T,
        __Cr_hash_1c9ed<*const T>,
        __Cr_equal_to_7c429<*const T>,
        allocator<*const T>,
        *const T,
        __Cr___hash_table_761e3<*const T, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>, *const T>,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        *const T,
        __Cr_hash_1c9ed<*const T>,
        __Cr_equal_to_7c429<*const T>,
        allocator<*const T>,
        *const T,
        __Cr___hash_table_761e3<*const T, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>, *const T>,
    >,
    __arg: *mut *const T,
) -> pair<__hash_iterator<*mut __hash_node<*const T, *const T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<*const T, *const T>,
        __hash_node_destructor<allocator<__hash_node<*const T, *const T>>>,
        __hash_node<*const T, *const T>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_3afdb::<
        *const T,
        __Cr_hash_1c9ed<*const T>,
        __Cr_equal_to_7c429<*const T>,
        allocator<*const T>,
        *const T,
        __Cr___hash_table_761e3<*const T, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>, *const T>,
    >::__Cr_call_T_T_const_1f2bb(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_4ec43<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        *const T,
        __Cr_hash_1c9ed<*const T>,
        __Cr_equal_to_7c429<*const T>,
        allocator<*const T>,
        *const *const T,
        __Cr___hash_table_761e3<*const T, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>, *const T>,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        *const T,
        __Cr_hash_1c9ed<*const T>,
        __Cr_equal_to_7c429<*const T>,
        allocator<*const T>,
        *const *const T,
        __Cr___hash_table_761e3<*const T, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>, *const T>,
    >,
    __arg: *const *const T,
) -> pair<__hash_iterator<*mut __hash_node<*const T, *const T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<*const T, *const T>,
        __hash_node_destructor<allocator<__hash_node<*const T, *const T>>>,
        __hash_node<*const T, *const T>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_3afdb::<
        *const T,
        __Cr_hash_1c9ed<*const T>,
        __Cr_equal_to_7c429<*const T>,
        allocator<*const T>,
        *const *const T,
        __Cr___hash_table_761e3<*const T, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>, *const T>,
    >::__Cr_call_T_T_const_04031(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "unittests")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_4009f<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        *const T,
        __Cr_less_755af<*const T>,
        allocator<*const T>,
        *const *const T,
        __Cr___tree_16ad7<*const T, __Cr_less_755af<*const T>, allocator<*const T>>,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        *const T,
        __Cr_less_755af<*const T>,
        allocator<*const T>,
        *const *const T,
        __Cr___tree_16ad7<*const T, __Cr_less_755af<*const T>, allocator<*const T>>,
    >,
    __arg: *const *const T,
) -> pair<__tree_iterator<*const T, *mut __Cr___tree_node_c55ed<*const T, *const T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<*const T, *const T>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<*const T, *const T>>>,
        __Cr___tree_node_c55ed<*const T, *const T>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        *const T,
        __Cr_less_755af<*const T>,
        allocator<*const T>,
        *const *const T,
        __Cr___tree_16ad7<*const T, __Cr_less_755af<*const T>, allocator<*const T>>,
    >::__Cr_call_T_T_const_047e3(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_92971<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        *mut T,
        __Cr_less_755af<*mut T>,
        allocator<*mut T>,
        *const *mut T,
        __Cr___tree_16ad7<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        *mut T,
        __Cr_less_755af<*mut T>,
        allocator<*mut T>,
        *const *mut T,
        __Cr___tree_16ad7<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>,
    >,
    __arg: *const *mut T,
) -> pair<__tree_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<*mut T, *mut T>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<*mut T, *mut T>>>,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        *mut T,
        __Cr_less_755af<*mut T>,
        allocator<*mut T>,
        *const *mut T,
        __Cr___tree_16ad7<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>,
    >::__Cr_call_T_T_const_42911(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_97d0d<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        *mut T,
        __Cr_less_755af<*mut T>,
        allocator<*mut T>,
        *mut T,
        __Cr___tree_16ad7<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        *mut T,
        __Cr_less_755af<*mut T>,
        allocator<*mut T>,
        *mut T,
        __Cr___tree_16ad7<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>,
    >,
    __arg: *mut *mut T,
) -> pair<__tree_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<*mut T, *mut T>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<*mut T, *mut T>>>,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        *mut T,
        __Cr_less_755af<*mut T>,
        allocator<*mut T>,
        *mut T,
        __Cr___tree_16ad7<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>,
    >::__Cr_call_T_T_const_e7085(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_75b2d<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        *mut T,
        __Cr_hash_1c9ed<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
        allocator<*mut T>,
        *const *mut T,
        __Cr___hash_table_761e3<*mut T, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        *mut T,
        __Cr_hash_1c9ed<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
        allocator<*mut T>,
        *const *mut T,
        __Cr___hash_table_761e3<*mut T, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>,
    >,
    __arg: *const *mut T,
) -> pair<__hash_iterator<*mut __hash_node<*mut T, *mut T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<*mut T, *mut T>,
        __hash_node_destructor<allocator<__hash_node<*mut T, *mut T>>>,
        __hash_node<*mut T, *mut T>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_3afdb::<
        *mut T,
        __Cr_hash_1c9ed<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
        allocator<*mut T>,
        *const *mut T,
        __Cr___hash_table_761e3<*mut T, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>,
    >::__Cr_call_T_T_const_d9101(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl___priority_tag_1_Lambda_Lambda_i32_ref_43<_Arg: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        i32,
        __Cr_hash_27b25<i32>,
        __Cr_equal_to_7c429<i32>,
        allocator<i32>,
        _Arg,
        __hash_table_i32_hash_i32_f592,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        i32,
        __Cr_hash_27b25<i32>,
        __Cr_equal_to_7c429<i32>,
        allocator<i32>,
        _Arg,
        __hash_table_i32_hash_i32_f592,
    >,
    __arg: *mut i32,
) -> pair<__hash_iterator___hash_node_i32_void_ptr_ptr, bool> {
    __Cr___hash_table___emplace_unique_Lambda_792_3afdb::<
        i32,
        __Cr_hash_27b25<i32>,
        __Cr_equal_to_7c429<i32>,
        allocator<i32>,
        _Arg,
        __hash_table_i32_hash_i32_f592,
    >::__Cr_call_i32_ref_i32_ref_const_7a89f(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_6644d<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        shared_ptr<T, *mut T>,
        hash<shared_ptr<T, *mut T>>,
        __Cr_equal_to_7c429<shared_ptr<T, *mut T>>,
        allocator<shared_ptr<T, *mut T>>,
        *const shared_ptr<T, *mut T>,
        __Cr___hash_table_761e3<
            shared_ptr<T, *mut T>,
            hash<shared_ptr<T, *mut T>>,
            __Cr_equal_to_7c429<shared_ptr<T, *mut T>>,
            shared_ptr<T, *mut T>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        shared_ptr<T, *mut T>,
        hash<shared_ptr<T, *mut T>>,
        __Cr_equal_to_7c429<shared_ptr<T, *mut T>>,
        allocator<shared_ptr<T, *mut T>>,
        *const shared_ptr<T, *mut T>,
        __Cr___hash_table_761e3<
            shared_ptr<T, *mut T>,
            hash<shared_ptr<T, *mut T>>,
            __Cr_equal_to_7c429<shared_ptr<T, *mut T>>,
            shared_ptr<T, *mut T>,
        >,
    >,
    __arg: *const shared_ptr<T, *mut T>,
) -> pair<__hash_iterator<*mut __hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
        __hash_node_destructor<allocator<__hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>>>,
        __hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_3afdb::<
        shared_ptr<T, *mut T>,
        hash<shared_ptr<T, *mut T>>,
        __Cr_equal_to_7c429<shared_ptr<T, *mut T>>,
        allocator<shared_ptr<T, *mut T>>,
        *const shared_ptr<T, *mut T>,
        __Cr___hash_table_761e3<
            shared_ptr<T, *mut T>,
            hash<shared_ptr<T, *mut T>>,
            __Cr_equal_to_7c429<shared_ptr<T, *mut T>>,
            shared_ptr<T, *mut T>,
        >,
    >::__Cr_call_T_T_const_1cdaf(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_bcab9<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        shared_ptr<T, *mut T>,
        __Cr_less_755af<shared_ptr<T, *mut T>>,
        allocator<shared_ptr<T, *mut T>>,
        shared_ptr<T, *mut T>,
        __Cr___tree_16ad7<
            shared_ptr<T, *mut T>,
            __Cr_less_755af<shared_ptr<T, *mut T>>,
            allocator<shared_ptr<T, *mut T>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        shared_ptr<T, *mut T>,
        __Cr_less_755af<shared_ptr<T, *mut T>>,
        allocator<shared_ptr<T, *mut T>>,
        shared_ptr<T, *mut T>,
        __Cr___tree_16ad7<
            shared_ptr<T, *mut T>,
            __Cr_less_755af<shared_ptr<T, *mut T>>,
            allocator<shared_ptr<T, *mut T>>,
        >,
    >,
    __arg: *mut shared_ptr<T, *mut T>,
) -> pair<
    __tree_iterator<shared_ptr<T, *mut T>, *mut __Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>>>,
        __Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        shared_ptr<T, *mut T>,
        __Cr_less_755af<shared_ptr<T, *mut T>>,
        allocator<shared_ptr<T, *mut T>>,
        shared_ptr<T, *mut T>,
        __Cr___tree_16ad7<
            shared_ptr<T, *mut T>,
            __Cr_less_755af<shared_ptr<T, *mut T>>,
            allocator<shared_ptr<T, *mut T>>,
        >,
    >::__Cr_call_T_T_const_62fcf(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_usize_a4db(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_d170b,
    p3: __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_841_3a039,
    __arg: *const usize,
) -> pair<__hash_iterator___hash_node_usize_void_ptr_ptr, bool> {
    __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_d170b::__Cr_call_usize_ref_usize_ref_const_415ff(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl___priority_tag_1_Lambda_Lambda_usize_ref_43<_Arg: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        usize,
        __Cr_hash_27b25<usize>,
        __Cr_equal_to_7c429<usize>,
        allocator<usize>,
        _Arg,
        __hash_table_usize_hash_usize_091a,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        usize,
        __Cr_hash_27b25<usize>,
        __Cr_equal_to_7c429<usize>,
        allocator<usize>,
        _Arg,
        __hash_table_usize_hash_usize_091a,
    >,
    __arg: *mut usize,
) -> pair<__hash_iterator___hash_node_usize_void_ptr_ptr, bool> {
    __Cr___hash_table___emplace_unique_Lambda_792_3afdb::<
        usize,
        __Cr_hash_27b25<usize>,
        __Cr_equal_to_7c429<usize>,
        allocator<usize>,
        _Arg,
        __hash_table_usize_hash_usize_091a,
    >::__Cr_call_usize_ref_usize_ref_const_ddfc7(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_Region_ptr_9d2c(
    p1: __priority_tag_1,
    __with_key: __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1078,
    p3: __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1090,
    __arg: *const *mut RegionAllocator_Region,
) -> pair<__tree_iterator_Region_ptr_6d94, bool> {
    __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1078::__Cr_call_Region_ptr_ref_Region_ptr_ref_const_ad626(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_Region_ptr_2122(
    p1: __priority_tag_1,
    __with_key: __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1078,
    p3: __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1090,
    __arg: *const *mut RegionAllocator_Region,
) -> pair<__tree_iterator_Region_ptr_6d94, bool> {
    __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1078::__Cr_call_Region_ptr_ref_Region_ptr_ref_const_b2717(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_58eab(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table_Builtin_9c68___emplace_unique_Builtin_ref_Lambda_792_81f3c,
    p3: __Cr___hash_table_Builtin_9c68___emplace_unique_Builtin_ref_Lambda_841_c7de2,
    __arg: *const i32,
) -> pair<__hash_iterator___hash_node_i32_void_ptr_ptr, bool> {
    __Cr___hash_table_Builtin_9c68___emplace_unique_Builtin_ref_Lambda_792_81f3c::__Cr_call_T_T_const_24517(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_Segment_ref<T: Copy, const N: usize>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        SegmentedTable_Segment<T, N>,
        __Cr_less_755af<SegmentedTable_Segment<T, N>>,
        allocator<SegmentedTable_Segment<T, N>>,
        *const SegmentedTable_Segment<T, N>,
        __Cr___tree_16ad7<
            SegmentedTable_Segment<T, N>,
            __Cr_less_755af<SegmentedTable_Segment<T, N>>,
            allocator<SegmentedTable_Segment<T, N>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        SegmentedTable_Segment<T, N>,
        __Cr_less_755af<SegmentedTable_Segment<T, N>>,
        allocator<SegmentedTable_Segment<T, N>>,
        *const SegmentedTable_Segment<T, N>,
        __Cr___tree_16ad7<
            SegmentedTable_Segment<T, N>,
            __Cr_less_755af<SegmentedTable_Segment<T, N>>,
            allocator<SegmentedTable_Segment<T, N>>,
        >,
    >,
    __arg: *const SegmentedTable_Segment<T, N>,
) -> pair<
    __tree_iterator<
        SegmentedTable_Segment<T, N>,
        *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
        __tree_node_destructor<
            allocator<__Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>>,
        >,
        __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        SegmentedTable_Segment<T, N>,
        __Cr_less_755af<SegmentedTable_Segment<T, N>>,
        allocator<SegmentedTable_Segment<T, N>>,
        *const SegmentedTable_Segment<T, N>,
        __Cr___tree_16ad7<
            SegmentedTable_Segment<T, N>,
            __Cr_less_755af<SegmentedTable_Segment<T, N>>,
            allocator<SegmentedTable_Segment<T, N>>,
        >,
    >::call_Segment_ref(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_70597<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        *mut T,
        __Cr_hash_1c9ed<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
        allocator<*mut T>,
        *mut T,
        __Cr___hash_table_761e3<*mut T, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        *mut T,
        __Cr_hash_1c9ed<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
        allocator<*mut T>,
        *mut T,
        __Cr___hash_table_761e3<*mut T, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>,
    >,
    __arg: *mut *mut T,
) -> pair<__hash_iterator<*mut __hash_node<*mut T, *mut T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<*mut T, *mut T>,
        __hash_node_destructor<allocator<__hash_node<*mut T, *mut T>>>,
        __hash_node<*mut T, *mut T>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_3afdb::<
        *mut T,
        __Cr_hash_1c9ed<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
        allocator<*mut T>,
        *mut T,
        __Cr___hash_table_761e3<*mut T, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>,
    >::__Cr_call_T_T_const_746ff(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_383bf<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        *mut T,
        crate::src::base::hashing::hash<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
        ZoneAllocator<*mut T>,
        *const *mut T,
        __Cr___hash_table_51e7d<*mut T, crate::src::base::hashing::hash<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        *mut T,
        crate::src::base::hashing::hash<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
        ZoneAllocator<*mut T>,
        *const *mut T,
        __Cr___hash_table_51e7d<*mut T, crate::src::base::hashing::hash<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>,
    >,
    __arg: *const *mut T,
) -> pair<__hash_iterator<*mut __hash_node<*mut T, *mut T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<*mut T, *mut T>,
        __hash_node_destructor<ZoneAllocator<__hash_node<*mut T, *mut T>>>,
        __hash_node<*mut T, *mut T>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_3afdb::<
        *mut T,
        crate::src::base::hashing::hash<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
        ZoneAllocator<*mut T>,
        *const *mut T,
        __Cr___hash_table_51e7d<*mut T, crate::src::base::hashing::hash<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>,
    >::__Cr_call_T_T_const_244c7(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_38783<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        *mut T,
        __Cr_less_755af<*mut T>,
        ZoneAllocator<*mut T>,
        *const *mut T,
        __Cr___tree_07227<
            *mut T,
            __Cr_less_755af<*mut T>,
            ZoneAllocator<*mut T>,
            ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        *mut T,
        __Cr_less_755af<*mut T>,
        ZoneAllocator<*mut T>,
        *const *mut T,
        __Cr___tree_07227<
            *mut T,
            __Cr_less_755af<*mut T>,
            ZoneAllocator<*mut T>,
            ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>,
        >,
    >,
    __arg: *const *mut T,
) -> pair<__tree_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<*mut T, *mut T>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>>,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        *mut T,
        __Cr_less_755af<*mut T>,
        ZoneAllocator<*mut T>,
        *const *mut T,
        __Cr___tree_07227<
            *mut T,
            __Cr_less_755af<*mut T>,
            ZoneAllocator<*mut T>,
            ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>,
        >,
    >::__Cr_call_T_T_const_58cc9(&raw const __with_key, __arg, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_32cb5<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __tree___insert_range_unique_Lambda_1186<
        *mut T,
        __Cr_less_755af<*mut T>,
        allocator<*mut T>,
        *const *mut T,
        __Cr___tree_16ad7<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >,
    p3: __tree___insert_range_unique_Lambda_1202<
        *mut T,
        __Cr_less_755af<*mut T>,
        allocator<*mut T>,
        *const *mut T,
        __Cr___tree_16ad7<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >,
    __arg: *const *mut T,
) where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<*mut T, *mut T>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<*mut T, *mut T>>>,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >: rt::Destroy,
{
    __tree___insert_range_unique_Lambda_1186::<
        *mut T,
        __Cr_less_755af<*mut T>,
        allocator<*mut T>,
        *const *mut T,
        __Cr___tree_16ad7<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >::__Cr_call_T_T_const_52f79(&raw const __with_key, __arg, __arg);
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_15dcd<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __tree___insert_range_unique_Lambda_1186<
        *mut T,
        __Cr_less_755af<*mut T>,
        ZoneAllocator<*mut T>,
        __tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>,
        __Cr___tree_07227<
            *mut T,
            __Cr_less_755af<*mut T>,
            ZoneAllocator<*mut T>,
            ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>,
        >,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >,
    p3: __tree___insert_range_unique_Lambda_1202<
        *mut T,
        __Cr_less_755af<*mut T>,
        ZoneAllocator<*mut T>,
        __tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>,
        __Cr___tree_07227<
            *mut T,
            __Cr_less_755af<*mut T>,
            ZoneAllocator<*mut T>,
            ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>,
        >,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >,
    __arg: *const *mut T,
) where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<*mut T, *mut T>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>>,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >: rt::Destroy,
{
    __tree___insert_range_unique_Lambda_1186::<
        *mut T,
        __Cr_less_755af<*mut T>,
        ZoneAllocator<*mut T>,
        __tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>,
        __Cr___tree_07227<
            *mut T,
            __Cr_less_755af<*mut T>,
            ZoneAllocator<*mut T>,
            ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>,
        >,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >::__Cr_call_T_T_const_92aef(&raw const __with_key, __arg, __arg);
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_bab0b<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        __hash_value_type<*const Block, T>,
        __unordered_map_hasher<
            *const Block,
            pair<*const Block, T>,
            crate::src::base::hashing::hash<*const Block>,
            __Cr_equal_to_7c429<*const Block>,
        >,
        __unordered_map_equal<
            *const Block,
            pair<*const Block, T>,
            __Cr_equal_to_7c429<*const Block>,
            crate::src::base::hashing::hash<*const Block>,
        >,
        ZoneAllocator<pair<*const Block, T>>,
        pair<*const Block, T>,
        __Cr___hash_table_51e7d<
            __hash_value_type<*const Block, T>,
            __unordered_map_hasher<
                *const Block,
                pair<*const Block, T>,
                crate::src::base::hashing::hash<*const Block>,
                __Cr_equal_to_7c429<*const Block>,
            >,
            __unordered_map_equal<
                *const Block,
                pair<*const Block, T>,
                __Cr_equal_to_7c429<*const Block>,
                crate::src::base::hashing::hash<*const Block>,
            >,
            pair<*const Block, T>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        __hash_value_type<*const Block, T>,
        __unordered_map_hasher<
            *const Block,
            pair<*const Block, T>,
            crate::src::base::hashing::hash<*const Block>,
            __Cr_equal_to_7c429<*const Block>,
        >,
        __unordered_map_equal<
            *const Block,
            pair<*const Block, T>,
            __Cr_equal_to_7c429<*const Block>,
            crate::src::base::hashing::hash<*const Block>,
        >,
        ZoneAllocator<pair<*const Block, T>>,
        pair<*const Block, T>,
        __Cr___hash_table_51e7d<
            __hash_value_type<*const Block, T>,
            __unordered_map_hasher<
                *const Block,
                pair<*const Block, T>,
                crate::src::base::hashing::hash<*const Block>,
                __Cr_equal_to_7c429<*const Block>,
            >,
            __unordered_map_equal<
                *const Block,
                pair<*const Block, T>,
                __Cr_equal_to_7c429<*const Block>,
                crate::src::base::hashing::hash<*const Block>,
            >,
            pair<*const Block, T>,
        >,
    >,
    __arg: *mut pair<*const Block, T>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>>>,
        __hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_3afdb::<
        __hash_value_type<*const Block, T>,
        __unordered_map_hasher<
            *const Block,
            pair<*const Block, T>,
            crate::src::base::hashing::hash<*const Block>,
            __Cr_equal_to_7c429<*const Block>,
        >,
        __unordered_map_equal<
            *const Block,
            pair<*const Block, T>,
            __Cr_equal_to_7c429<*const Block>,
            crate::src::base::hashing::hash<*const Block>,
        >,
        ZoneAllocator<pair<*const Block, T>>,
        pair<*const Block, T>,
        __Cr___hash_table_51e7d<
            __hash_value_type<*const Block, T>,
            __unordered_map_hasher<
                *const Block,
                pair<*const Block, T>,
                crate::src::base::hashing::hash<*const Block>,
                __Cr_equal_to_7c429<*const Block>,
            >,
            __unordered_map_equal<
                *const Block,
                pair<*const Block, T>,
                __Cr_equal_to_7c429<*const Block>,
                crate::src::base::hashing::hash<*const Block>,
            >,
            pair<*const Block, T>,
        >,
    >::call_Block_ptr_ref_T_const(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_d129b<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        __hash_value_type<*const T, usize>,
        __unordered_map_hasher<
            *const T,
            pair<*const T, usize>,
            __Cr_hash_1c9ed<*const T>,
            __Cr_equal_to_7c429<*const T>,
        >,
        __unordered_map_equal<
            *const T,
            pair<*const T, usize>,
            __Cr_equal_to_7c429<*const T>,
            __Cr_hash_1c9ed<*const T>,
        >,
        allocator<pair<*const T, usize>>,
        pair<*const T, usize>,
        __Cr___hash_table_761e3<
            __hash_value_type<*const T, usize>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, usize>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, usize>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, usize>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        __hash_value_type<*const T, usize>,
        __unordered_map_hasher<
            *const T,
            pair<*const T, usize>,
            __Cr_hash_1c9ed<*const T>,
            __Cr_equal_to_7c429<*const T>,
        >,
        __unordered_map_equal<
            *const T,
            pair<*const T, usize>,
            __Cr_equal_to_7c429<*const T>,
            __Cr_hash_1c9ed<*const T>,
        >,
        allocator<pair<*const T, usize>>,
        pair<*const T, usize>,
        __Cr___hash_table_761e3<
            __hash_value_type<*const T, usize>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, usize>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, usize>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, usize>,
        >,
    >,
    __arg: *mut pair<*const T, usize>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>>>,
        __hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_3afdb::<
        __hash_value_type<*const T, usize>,
        __unordered_map_hasher<
            *const T,
            pair<*const T, usize>,
            __Cr_hash_1c9ed<*const T>,
            __Cr_equal_to_7c429<*const T>,
        >,
        __unordered_map_equal<
            *const T,
            pair<*const T, usize>,
            __Cr_equal_to_7c429<*const T>,
            __Cr_hash_1c9ed<*const T>,
        >,
        allocator<pair<*const T, usize>>,
        pair<*const T, usize>,
        __Cr___hash_table_761e3<
            __hash_value_type<*const T, usize>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, usize>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, usize>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, usize>,
        >,
    >::__Cr_call_T_T_const_91019(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_638c7<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __unordered_map_hasher<
            i32,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_hash_27b25<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            i32,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_equal_to_7c429<i32>,
            __Cr_hash_27b25<i32>,
        >,
        allocator<pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __unordered_map_hasher<
            i32,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_hash_27b25<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            i32,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_equal_to_7c429<i32>,
            __Cr_hash_27b25<i32>,
        >,
        allocator<pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    __arg: *mut pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_3afdb::<
        __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __unordered_map_hasher<
            i32,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_hash_27b25<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            i32,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_equal_to_7c429<i32>,
            __Cr_hash_27b25<i32>,
        >,
        allocator<pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >::__Cr_call_i32_ref_T_const_1e34b(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_e8f21<T: Copy, U: Copy, V: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        __hash_value_type<i32, SnapshotTableKey<T, U, V>>,
        __unordered_map_hasher<
            i32,
            pair<i32, SnapshotTableKey<T, U, V>>,
            crate::src::base::hashing::hash<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            i32,
            pair<i32, SnapshotTableKey<T, U, V>>,
            __Cr_equal_to_7c429<i32>,
            crate::src::base::hashing::hash<i32>,
        >,
        ZoneAllocator<pair<i32, SnapshotTableKey<T, U, V>>>,
        pair<i32, SnapshotTableKey<T, U, V>>,
        __Cr___hash_table_51e7d<
            __hash_value_type<i32, SnapshotTableKey<T, U, V>>,
            __unordered_map_hasher<
                i32,
                pair<i32, SnapshotTableKey<T, U, V>>,
                crate::src::base::hashing::hash<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, SnapshotTableKey<T, U, V>>,
                __Cr_equal_to_7c429<i32>,
                crate::src::base::hashing::hash<i32>,
            >,
            pair<i32, SnapshotTableKey<T, U, V>>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        __hash_value_type<i32, SnapshotTableKey<T, U, V>>,
        __unordered_map_hasher<
            i32,
            pair<i32, SnapshotTableKey<T, U, V>>,
            crate::src::base::hashing::hash<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            i32,
            pair<i32, SnapshotTableKey<T, U, V>>,
            __Cr_equal_to_7c429<i32>,
            crate::src::base::hashing::hash<i32>,
        >,
        ZoneAllocator<pair<i32, SnapshotTableKey<T, U, V>>>,
        pair<i32, SnapshotTableKey<T, U, V>>,
        __Cr___hash_table_51e7d<
            __hash_value_type<i32, SnapshotTableKey<T, U, V>>,
            __unordered_map_hasher<
                i32,
                pair<i32, SnapshotTableKey<T, U, V>>,
                crate::src::base::hashing::hash<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, SnapshotTableKey<T, U, V>>,
                __Cr_equal_to_7c429<i32>,
                crate::src::base::hashing::hash<i32>,
            >,
            pair<i32, SnapshotTableKey<T, U, V>>,
        >,
    >,
    __arg: *mut pair<i32, SnapshotTableKey<T, U, V>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<__hash_value_type<i32, SnapshotTableKey<T, U, V>>, pair<i32, SnapshotTableKey<T, U, V>>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<i32, SnapshotTableKey<T, U, V>>, pair<i32, SnapshotTableKey<T, U, V>>>,
        __hash_node_destructor<
            ZoneAllocator<
                __hash_node<__hash_value_type<i32, SnapshotTableKey<T, U, V>>, pair<i32, SnapshotTableKey<T, U, V>>>,
            >,
        >,
        __hash_node<__hash_value_type<i32, SnapshotTableKey<T, U, V>>, pair<i32, SnapshotTableKey<T, U, V>>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_3afdb::<
        __hash_value_type<i32, SnapshotTableKey<T, U, V>>,
        __unordered_map_hasher<
            i32,
            pair<i32, SnapshotTableKey<T, U, V>>,
            crate::src::base::hashing::hash<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            i32,
            pair<i32, SnapshotTableKey<T, U, V>>,
            __Cr_equal_to_7c429<i32>,
            crate::src::base::hashing::hash<i32>,
        >,
        ZoneAllocator<pair<i32, SnapshotTableKey<T, U, V>>>,
        pair<i32, SnapshotTableKey<T, U, V>>,
        __Cr___hash_table_51e7d<
            __hash_value_type<i32, SnapshotTableKey<T, U, V>>,
            __unordered_map_hasher<
                i32,
                pair<i32, SnapshotTableKey<T, U, V>>,
                crate::src::base::hashing::hash<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, SnapshotTableKey<T, U, V>>,
                __Cr_equal_to_7c429<i32>,
                crate::src::base::hashing::hash<i32>,
            >,
            pair<i32, SnapshotTableKey<T, U, V>>,
        >,
    >::__Cr_call_i32_ref_T_const_9a893(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_321db<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        allocator<pair<i32, *mut T>>,
        pair<i32, *mut T>,
        __Cr___tree_16ad7<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            allocator<pair<i32, *mut T>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        allocator<pair<i32, *mut T>>,
        pair<i32, *mut T>,
        __Cr___tree_16ad7<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            allocator<pair<i32, *mut T>>,
        >,
    >,
    __arg: *mut pair<i32, *mut T>,
) -> pair<
    __tree_iterator<
        __value_type<i32, *mut T>,
        *mut __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>>,
        __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        allocator<pair<i32, *mut T>>,
        pair<i32, *mut T>,
        __Cr___tree_16ad7<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            allocator<pair<i32, *mut T>>,
        >,
    >::call_i32_ref_T_const(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "shell")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_ef247<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<pair<string, i32>, Global<T>>,
        __map_value_compare<pair<string, i32>, pair<pair<string, i32>, Global<T>>, less_pair_string_ModuleType>,
        allocator<pair<pair<string, i32>, Global<T>>>,
        pair<pair<string, i32>, Global<T>>,
        __Cr___tree_16ad7<
            __value_type<pair<string, i32>, Global<T>>,
            __map_value_compare<pair<string, i32>, pair<pair<string, i32>, Global<T>>, less_pair_string_ModuleType>,
            allocator<pair<pair<string, i32>, Global<T>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<pair<string, i32>, Global<T>>,
        __map_value_compare<pair<string, i32>, pair<pair<string, i32>, Global<T>>, less_pair_string_ModuleType>,
        allocator<pair<pair<string, i32>, Global<T>>>,
        pair<pair<string, i32>, Global<T>>,
        __Cr___tree_16ad7<
            __value_type<pair<string, i32>, Global<T>>,
            __map_value_compare<pair<string, i32>, pair<pair<string, i32>, Global<T>>, less_pair_string_ModuleType>,
            allocator<pair<pair<string, i32>, Global<T>>>,
        >,
    >,
    __arg: *mut pair<pair<string, i32>, Global<T>>,
) -> pair<
    __tree_iterator<
        __value_type<pair<string, i32>, Global<T>>,
        *mut __Cr___tree_node_c55ed<__value_type<pair<string, i32>, Global<T>>, pair<pair<string, i32>, Global<T>>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<pair<string, i32>, Global<T>>, pair<pair<string, i32>, Global<T>>>,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<__value_type<pair<string, i32>, Global<T>>, pair<pair<string, i32>, Global<T>>>,
            >,
        >,
        __Cr___tree_node_c55ed<__value_type<pair<string, i32>, Global<T>>, pair<pair<string, i32>, Global<T>>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        __value_type<pair<string, i32>, Global<T>>,
        __map_value_compare<pair<string, i32>, pair<pair<string, i32>, Global<T>>, less_pair_string_ModuleType>,
        allocator<pair<pair<string, i32>, Global<T>>>,
        pair<pair<string, i32>, Global<T>>,
        __Cr___tree_16ad7<
            __value_type<pair<string, i32>, Global<T>>,
            __map_value_compare<pair<string, i32>, pair<pair<string, i32>, Global<T>>, less_pair_string_ModuleType>,
            allocator<pair<pair<string, i32>, Global<T>>>,
        >,
    >::call_pair_string_ModuleType_ref(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_a7961<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __map_value_compare<
            string,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_less_755af<string>,
        >,
        allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __Cr___tree_16ad7<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __map_value_compare<
                string,
                pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_less_755af<string>,
            >,
            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __map_value_compare<
            string,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_less_755af<string>,
        >,
        allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __Cr___tree_16ad7<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __map_value_compare<
                string,
                pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_less_755af<string>,
            >,
            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >,
    >,
    __arg: *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
) -> pair<
    __tree_iterator<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        *mut __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __map_value_compare<
            string,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_less_755af<string>,
        >,
        allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __Cr___tree_16ad7<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __map_value_compare<
                string,
                pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_less_755af<string>,
            >,
            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >,
    >::__Cr_call_string_ref_T_const_5e725(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_e8e27<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
        allocator<pair<string, T>>,
        pair<string, T>,
        __Cr___tree_16ad7<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
            allocator<pair<string, T>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
        allocator<pair<string, T>>,
        pair<string, T>,
        __Cr___tree_16ad7<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
            allocator<pair<string, T>>,
        >,
    >,
    __arg: *mut pair<string, T>,
) -> pair<
    __tree_iterator<__value_type<string, T>, *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>>,
        __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
        allocator<pair<string, T>>,
        pair<string, T>,
        __Cr___tree_16ad7<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
            allocator<pair<string, T>>,
        >,
    >::__Cr_call_string_ref_T_const_b9343(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_674d5<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<u32, T>,
        __map_value_compare<u32, pair<u32, T>, __Cr_less_755af<u32>>,
        allocator<pair<u32, T>>,
        pair<u32, T>,
        __Cr___tree_16ad7<
            __value_type<u32, T>,
            __map_value_compare<u32, pair<u32, T>, __Cr_less_755af<u32>>,
            allocator<pair<u32, T>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<u32, T>,
        __map_value_compare<u32, pair<u32, T>, __Cr_less_755af<u32>>,
        allocator<pair<u32, T>>,
        pair<u32, T>,
        __Cr___tree_16ad7<
            __value_type<u32, T>,
            __map_value_compare<u32, pair<u32, T>, __Cr_less_755af<u32>>,
            allocator<pair<u32, T>>,
        >,
    >,
    __arg: *mut pair<u32, T>,
) -> pair<__tree_iterator<__value_type<u32, T>, *mut __Cr___tree_node_51565<__value_type<u32, T>, pair<u32, T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_51565<__value_type<u32, T>, pair<u32, T>>,
        __tree_node_destructor<allocator<__Cr___tree_node_51565<__value_type<u32, T>, pair<u32, T>>>>,
        __Cr___tree_node_51565<__value_type<u32, T>, pair<u32, T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        __value_type<u32, T>,
        __map_value_compare<u32, pair<u32, T>, __Cr_less_755af<u32>>,
        allocator<pair<u32, T>>,
        pair<u32, T>,
        __Cr___tree_16ad7<
            __value_type<u32, T>,
            __map_value_compare<u32, pair<u32, T>, __Cr_less_755af<u32>>,
            allocator<pair<u32, T>>,
        >,
    >::call_u32_ref_T_const(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_a2b71<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
        allocator<pair<usize, T>>,
        pair<usize, T>,
        __Cr___hash_table_761e3<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
            pair<usize, T>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
        allocator<pair<usize, T>>,
        pair<usize, T>,
        __Cr___hash_table_761e3<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
            pair<usize, T>,
        >,
    >,
    __arg: *mut pair<usize, T>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_3afdb::<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
        allocator<pair<usize, T>>,
        pair<usize, T>,
        __Cr___hash_table_761e3<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
            pair<usize, T>,
        >,
    >::call_usize_ref_T_const(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_caca7<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<*mut T, FutexWaitList_HeadAndTail>,
        __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        *const pair<*mut T, FutexWaitList_HeadAndTail>,
        __Cr___tree_16ad7<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<*mut T, FutexWaitList_HeadAndTail>,
        __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        *const pair<*mut T, FutexWaitList_HeadAndTail>,
        __Cr___tree_16ad7<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        >,
    >,
    __arg: *const pair<*mut T, FutexWaitList_HeadAndTail>,
) -> pair<
    __tree_iterator<
        __value_type<*mut T, FutexWaitList_HeadAndTail>,
        *mut __Cr___tree_node_c55ed<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            pair<*mut T, FutexWaitList_HeadAndTail>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            pair<*mut T, FutexWaitList_HeadAndTail>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<*mut T, FutexWaitList_HeadAndTail>,
                    pair<*mut T, FutexWaitList_HeadAndTail>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            pair<*mut T, FutexWaitList_HeadAndTail>,
        >,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        __value_type<*mut T, FutexWaitList_HeadAndTail>,
        __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        *const pair<*mut T, FutexWaitList_HeadAndTail>,
        __Cr___tree_16ad7<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        >,
    >::__Cr_call_T_T_const_24b97(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_fc263<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<*mut T, FutexWaitList_HeadAndTail>,
        __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        pair<*mut T, FutexWaitList_HeadAndTail>,
        __Cr___tree_16ad7<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<*mut T, FutexWaitList_HeadAndTail>,
        __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        pair<*mut T, FutexWaitList_HeadAndTail>,
        __Cr___tree_16ad7<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        >,
    >,
    __arg: *mut pair<*mut T, FutexWaitList_HeadAndTail>,
) -> pair<
    __tree_iterator<
        __value_type<*mut T, FutexWaitList_HeadAndTail>,
        *mut __Cr___tree_node_c55ed<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            pair<*mut T, FutexWaitList_HeadAndTail>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            pair<*mut T, FutexWaitList_HeadAndTail>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<*mut T, FutexWaitList_HeadAndTail>,
                    pair<*mut T, FutexWaitList_HeadAndTail>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            pair<*mut T, FutexWaitList_HeadAndTail>,
        >,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        __value_type<*mut T, FutexWaitList_HeadAndTail>,
        __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        pair<*mut T, FutexWaitList_HeadAndTail>,
        __Cr___tree_16ad7<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        >,
    >::__Cr_call_T_T_const_65f0b(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_58845<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<MoveKey, T>,
        __map_value_compare<MoveKey, pair<MoveKey, T>, __Cr_less_755af<MoveKey>>,
        ZoneAllocator<pair<MoveKey, T>>,
        pair<MoveKey, T>,
        __Cr___tree_07227<
            __value_type<MoveKey, T>,
            __map_value_compare<MoveKey, pair<MoveKey, T>, __Cr_less_755af<MoveKey>>,
            ZoneAllocator<pair<MoveKey, T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<MoveKey, T>, pair<MoveKey, T>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<MoveKey, T>,
        __map_value_compare<MoveKey, pair<MoveKey, T>, __Cr_less_755af<MoveKey>>,
        ZoneAllocator<pair<MoveKey, T>>,
        pair<MoveKey, T>,
        __Cr___tree_07227<
            __value_type<MoveKey, T>,
            __map_value_compare<MoveKey, pair<MoveKey, T>, __Cr_less_755af<MoveKey>>,
            ZoneAllocator<pair<MoveKey, T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<MoveKey, T>, pair<MoveKey, T>>>,
        >,
    >,
    __arg: *mut pair<MoveKey, T>,
) -> pair<
    __tree_iterator<__value_type<MoveKey, T>, *mut __Cr___tree_node_c55ed<__value_type<MoveKey, T>, pair<MoveKey, T>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<MoveKey, T>, pair<MoveKey, T>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<MoveKey, T>, pair<MoveKey, T>>>>,
        __Cr___tree_node_c55ed<__value_type<MoveKey, T>, pair<MoveKey, T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        __value_type<MoveKey, T>,
        __map_value_compare<MoveKey, pair<MoveKey, T>, __Cr_less_755af<MoveKey>>,
        ZoneAllocator<pair<MoveKey, T>>,
        pair<MoveKey, T>,
        __Cr___tree_07227<
            __value_type<MoveKey, T>,
            __map_value_compare<MoveKey, pair<MoveKey, T>, __Cr_less_755af<MoveKey>>,
            ZoneAllocator<pair<MoveKey, T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<MoveKey, T>, pair<MoveKey, T>>>,
        >,
    >::call_MoveKey_ref(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_41633<T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        pair<*mut T, U>,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        pair<*mut T, U>,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >,
    __arg: *mut pair<*mut T, U>,
) -> pair<
    __tree_iterator<__value_type<*mut T, U>, *mut __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>>,
        __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        pair<*mut T, U>,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >::__Cr_call_T_T_const_60fd9(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_6c509<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<InstructionOperand, T>,
        __map_value_compare<InstructionOperand, pair<InstructionOperand, T>, OperandAsKeyLess>,
        ZoneAllocator<pair<InstructionOperand, T>>,
        pair<InstructionOperand, T>,
        __Cr___tree_07227<
            __value_type<InstructionOperand, T>,
            __map_value_compare<InstructionOperand, pair<InstructionOperand, T>, OperandAsKeyLess>,
            ZoneAllocator<pair<InstructionOperand, T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<InstructionOperand, T>, pair<InstructionOperand, T>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<InstructionOperand, T>,
        __map_value_compare<InstructionOperand, pair<InstructionOperand, T>, OperandAsKeyLess>,
        ZoneAllocator<pair<InstructionOperand, T>>,
        pair<InstructionOperand, T>,
        __Cr___tree_07227<
            __value_type<InstructionOperand, T>,
            __map_value_compare<InstructionOperand, pair<InstructionOperand, T>, OperandAsKeyLess>,
            ZoneAllocator<pair<InstructionOperand, T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<InstructionOperand, T>, pair<InstructionOperand, T>>>,
        >,
    >,
    __arg: *mut pair<InstructionOperand, T>,
) -> pair<
    __tree_iterator<
        __value_type<InstructionOperand, T>,
        *mut __Cr___tree_node_c55ed<__value_type<InstructionOperand, T>, pair<InstructionOperand, T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<InstructionOperand, T>, pair<InstructionOperand, T>>,
        __tree_node_destructor<
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<InstructionOperand, T>, pair<InstructionOperand, T>>>,
        >,
        __Cr___tree_node_c55ed<__value_type<InstructionOperand, T>, pair<InstructionOperand, T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        __value_type<InstructionOperand, T>,
        __map_value_compare<InstructionOperand, pair<InstructionOperand, T>, OperandAsKeyLess>,
        ZoneAllocator<pair<InstructionOperand, T>>,
        pair<InstructionOperand, T>,
        __Cr___tree_07227<
            __value_type<InstructionOperand, T>,
            __map_value_compare<InstructionOperand, pair<InstructionOperand, T>, OperandAsKeyLess>,
            ZoneAllocator<pair<InstructionOperand, T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<InstructionOperand, T>, pair<InstructionOperand, T>>>,
        >,
    >::__Cr_call_InstructionOperand_ref_T_const_280d5(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_28473<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<InstructionOperand, *mut Assessment>,
        __map_value_compare_594b,
        ZoneAllocator_62fd,
        pair<InstructionOperand, *mut T>,
        __tree_22e9,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<InstructionOperand, *mut Assessment>,
        __map_value_compare_594b,
        ZoneAllocator_62fd,
        pair<InstructionOperand, *mut T>,
        __tree_22e9,
    >,
    __arg: *mut pair<InstructionOperand, *mut T>,
) -> pair<__tree_iterator_02cb, bool> {
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        __value_type<InstructionOperand, *mut Assessment>,
        __map_value_compare_594b,
        ZoneAllocator_62fd,
        pair<InstructionOperand, *mut T>,
        __tree_22e9,
    >::__Cr_call_InstructionOperand_ref_T_const_10f93(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_5052f<T: Copy, U: Copy, _Arg: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        _Arg,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        _Arg,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >,
    __arg: *mut pair<*mut T, U>,
) -> pair<
    __tree_iterator<__value_type<*mut T, U>, *mut __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>>,
        __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba457::<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        _Arg,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >::__Cr_call_T_T_const_f8321(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_72021<T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, U>>,
        pair<*mut T, U>,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, U>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, U>>,
        pair<*mut T, U>,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, U>,
        >,
    >,
    __arg: *mut pair<*mut T, U>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>,
        __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_3afdb::<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, U>>,
        pair<*mut T, U>,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, U>,
        >,
    >::__Cr_call_T_T_const_980f5(&raw const __with_key, &raw const (*__arg).first, __arg)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_T_68_208a1<T: Copy, U: Copy, V: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_hash_1c9ed<*mut T>,
            __Cr_equal_to_7c429<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_equal_to_7c429<*mut T>,
            __Cr_hash_1c9ed<*mut T>,
        >,
        allocator<pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>>,
        *mut V,
        __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_hash_1c9ed<*mut T>,
                __Cr_equal_to_7c429<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_equal_to_7c429<*mut T>,
                __Cr_hash_1c9ed<*mut T>,
            >,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_hash_1c9ed<*mut T>,
            __Cr_equal_to_7c429<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_equal_to_7c429<*mut T>,
            __Cr_hash_1c9ed<*mut T>,
        >,
        allocator<pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>>,
        *mut V,
        __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_hash_1c9ed<*mut T>,
                __Cr_equal_to_7c429<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_equal_to_7c429<*mut T>,
                __Cr_hash_1c9ed<*mut T>,
            >,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    __arg1: *mut *mut T,
    __arg2: *mut __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                    pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_33a4d::<
        __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_hash_1c9ed<*mut T>,
            __Cr_equal_to_7c429<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_equal_to_7c429<*mut T>,
            __Cr_hash_1c9ed<*mut T>,
        >,
        allocator<pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>>,
        *mut V,
        __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_hash_1c9ed<*mut T>,
                __Cr_equal_to_7c429<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_equal_to_7c429<*mut T>,
                __Cr_hash_1c9ed<*mut T>,
            >,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >::__Cr_call_T_T_T_const_0f1df(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_i32_ref_T_68_b7067<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            i32,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_hash_27b25<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            i32,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<i32>,
            __Cr_hash_27b25<i32>,
        >,
        allocator<pair<i32, __Cr_vector_a38e9<T, allocator<T>>>>,
        *mut i32,
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            i32,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_hash_27b25<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            i32,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<i32>,
            __Cr_hash_27b25<i32>,
        >,
        allocator<pair<i32, __Cr_vector_a38e9<T, allocator<T>>>>,
        *mut i32,
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __arg1: *mut i32,
    __arg2: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                    pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_33a4d::<
        __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            i32,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_hash_27b25<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            i32,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<i32>,
            __Cr_hash_27b25<i32>,
        >,
        allocator<pair<i32, __Cr_vector_a38e9<T, allocator<T>>>>,
        *mut i32,
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >::call_i32_ref_i32_ref_T_const(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "unittests")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_i32_ref_T_68_2005f<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, T>>,
        *const i32,
        *const T,
        __Cr___tree_07227<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, T>>,
        *const i32,
        *const T,
        __Cr___tree_07227<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>,
        >,
    >,
    __arg1: *const i32,
    __arg2: *const T,
) -> pair<__tree_iterator<__value_type<i32, T>, *mut __Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>>,
        __Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_f72ff::<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, T>>,
        *const i32,
        *const T,
        __Cr___tree_07227<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>,
        >,
    >::__Cr_call_i32_ref_i32_ref_T_const_e1995(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_i32_ref_T_68_3d719<
    T: Copy,
    _Arg1: Copy,
    _Arg2: Copy,
>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, T>>,
        _Arg1,
        _Arg2,
        __Cr___tree_07227<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, T>>,
        _Arg1,
        _Arg2,
        __Cr___tree_07227<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>,
        >,
    >,
    __arg1: *mut i32,
    __arg2: *mut T,
) -> pair<__tree_iterator<__value_type<i32, T>, *mut __Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>>,
        __Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_f72ff::<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, T>>,
        _Arg1,
        _Arg2,
        __Cr___tree_07227<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>,
        >,
    >::__Cr_call_i32_ref_i32_ref_T_const_b35df(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_i32_ref_T_68_5fadf<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, *mut T>>,
        *mut i32,
        *mut *mut T,
        __Cr___tree_07227<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, *mut T>>,
        *mut i32,
        *mut *mut T,
        __Cr___tree_07227<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>,
        >,
    >,
    __arg1: *mut i32,
    __arg2: *mut *mut T,
) -> pair<
    __tree_iterator<
        __value_type<i32, *mut T>,
        *mut __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>>,
        __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_f72ff::<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, *mut T>>,
        *mut i32,
        *mut *mut T,
        __Cr___tree_07227<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>,
        >,
    >::__Cr_call_i32_ref_i32_ref_T_const_d3159(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_pair_Node_ptr_us_a08a9<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<pair<*mut Node, usize>, T>,
        __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
        ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
        *const pair<*mut Node, usize>,
        *const T,
        __Cr___tree_07227<
            __value_type<pair<*mut Node, usize>, T>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
            ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
            >,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<pair<*mut Node, usize>, T>,
        __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
        ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
        *const pair<*mut Node, usize>,
        *const T,
        __Cr___tree_07227<
            __value_type<pair<*mut Node, usize>, T>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
            ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
            >,
        >,
    >,
    __arg1: *const pair<*mut Node, usize>,
    __arg2: *const T,
) -> pair<
    __tree_iterator<
        __value_type<pair<*mut Node, usize>, T>,
        *mut __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
        __tree_node_destructor<
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
            >,
        >,
        __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_f72ff::<
        __value_type<pair<*mut Node, usize>, T>,
        __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
        ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
        *const pair<*mut Node, usize>,
        *const T,
        __Cr___tree_07227<
            __value_type<pair<*mut Node, usize>, T>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
            ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
            >,
        >,
    >::__Cr_call_pair_Node_ptr_usize_ref_pair_Node_ptr_usize_ref_fe009(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_pair_Node_ptr_us_c5b8f<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<pair<*mut Node, usize>, T>,
        __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
        ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
        *mut pair<*mut Node, usize>,
        *mut T,
        __Cr___tree_07227<
            __value_type<pair<*mut Node, usize>, T>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
            ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
            >,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<pair<*mut Node, usize>, T>,
        __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
        ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
        *mut pair<*mut Node, usize>,
        *mut T,
        __Cr___tree_07227<
            __value_type<pair<*mut Node, usize>, T>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
            ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
            >,
        >,
    >,
    __arg1: *mut pair<*mut Node, usize>,
    __arg2: *mut T,
) -> pair<
    __tree_iterator<
        __value_type<pair<*mut Node, usize>, T>,
        *mut __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
        __tree_node_destructor<
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
            >,
        >,
        __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_f72ff::<
        __value_type<pair<*mut Node, usize>, T>,
        __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
        ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
        *mut pair<*mut Node, usize>,
        *mut T,
        __Cr___tree_07227<
            __value_type<pair<*mut Node, usize>, T>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
            ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
            >,
        >,
    >::__Cr_call_pair_Node_ptr_usize_ref_pair_Node_ptr_usize_ref_71d61(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_string_ref_T_68_a5921<
    T: Copy,
    _Arg2: Copy,
>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
        allocator<pair<string, T>>,
        *const string,
        _Arg2,
        __Cr___tree_16ad7<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
            allocator<pair<string, T>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
        allocator<pair<string, T>>,
        *const string,
        _Arg2,
        __Cr___tree_16ad7<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
            allocator<pair<string, T>>,
        >,
    >,
    __arg1: *const string,
    __arg2: *mut T,
) -> pair<
    __tree_iterator<__value_type<string, T>, *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>>,
        __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_f72ff::<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
        allocator<pair<string, T>>,
        *const string,
        _Arg2,
        __Cr___tree_16ad7<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
            allocator<pair<string, T>>,
        >,
    >::__Cr_call_string_ref_string_ref_T_const_92275(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "torque_base")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_string_ref_T_68_67433<
    T: Copy,
    _Arg2: Copy,
>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
        allocator<pair<string, T>>,
        *mut string,
        _Arg2,
        __Cr___tree_16ad7<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
            allocator<pair<string, T>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
        allocator<pair<string, T>>,
        *mut string,
        _Arg2,
        __Cr___tree_16ad7<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
            allocator<pair<string, T>>,
        >,
    >,
    __arg1: *mut string,
    __arg2: *mut T,
) -> pair<
    __tree_iterator<__value_type<string, T>, *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>>,
        __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_f72ff::<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
        allocator<pair<string, T>>,
        *mut string,
        _Arg2,
        __Cr___tree_16ad7<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
            allocator<pair<string, T>>,
        >,
    >::__Cr_call_string_ref_string_ref_T_const_e8209(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "redline")]
pub unsafe fn __try_key_extraction_impl___priority_tag_1_Lambda_Lambda_string_ref_Entry<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<string, SelectorRegistry_Entry<T>>,
        __map_value_compare<string, pair<string, SelectorRegistry_Entry<T>>, __Cr_less_755af<string>>,
        allocator<pair<string, SelectorRegistry_Entry<T>>>,
        *mut string,
        SelectorRegistry_Entry<T>,
        __Cr___tree_16ad7<
            __value_type<string, SelectorRegistry_Entry<T>>,
            __map_value_compare<string, pair<string, SelectorRegistry_Entry<T>>, __Cr_less_755af<string>>,
            allocator<pair<string, SelectorRegistry_Entry<T>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<string, SelectorRegistry_Entry<T>>,
        __map_value_compare<string, pair<string, SelectorRegistry_Entry<T>>, __Cr_less_755af<string>>,
        allocator<pair<string, SelectorRegistry_Entry<T>>>,
        *mut string,
        SelectorRegistry_Entry<T>,
        __Cr___tree_16ad7<
            __value_type<string, SelectorRegistry_Entry<T>>,
            __map_value_compare<string, pair<string, SelectorRegistry_Entry<T>>, __Cr_less_755af<string>>,
            allocator<pair<string, SelectorRegistry_Entry<T>>>,
        >,
    >,
    __arg1: *mut string,
    __arg2: *mut SelectorRegistry_Entry<T>,
) -> pair<
    __tree_iterator<
        __value_type<string, SelectorRegistry_Entry<T>>,
        *mut __Cr___tree_node_c55ed<
            __value_type<string, SelectorRegistry_Entry<T>>,
            pair<string, SelectorRegistry_Entry<T>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<string, SelectorRegistry_Entry<T>>,
            pair<string, SelectorRegistry_Entry<T>>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<string, SelectorRegistry_Entry<T>>,
                    pair<string, SelectorRegistry_Entry<T>>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<string, SelectorRegistry_Entry<T>>,
            pair<string, SelectorRegistry_Entry<T>>,
        >,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_f72ff::<
        __value_type<string, SelectorRegistry_Entry<T>>,
        __map_value_compare<string, pair<string, SelectorRegistry_Entry<T>>, __Cr_less_755af<string>>,
        allocator<pair<string, SelectorRegistry_Entry<T>>>,
        *mut string,
        SelectorRegistry_Entry<T>,
        __Cr___tree_16ad7<
            __value_type<string, SelectorRegistry_Entry<T>>,
            __map_value_compare<string, pair<string, SelectorRegistry_Entry<T>>, __Cr_less_755af<string>>,
            allocator<pair<string, SelectorRegistry_Entry<T>>>,
        >,
    >::call_string_ref_string_ref_Entry_ref_const(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_u32_ref_T_68_96ac3<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<u32, T>,
        __unordered_map_hasher<u32, pair<u32, T>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>,
        __unordered_map_equal<u32, pair<u32, T>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>,
        allocator<pair<u32, T>>,
        *mut u32,
        *mut T,
        __Cr___hash_table_761e3<
            __hash_value_type<u32, T>,
            __unordered_map_hasher<u32, pair<u32, T>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>,
            __unordered_map_equal<u32, pair<u32, T>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>,
            pair<u32, T>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<u32, T>,
        __unordered_map_hasher<u32, pair<u32, T>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>,
        __unordered_map_equal<u32, pair<u32, T>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>,
        allocator<pair<u32, T>>,
        *mut u32,
        *mut T,
        __Cr___hash_table_761e3<
            __hash_value_type<u32, T>,
            __unordered_map_hasher<u32, pair<u32, T>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>,
            __unordered_map_equal<u32, pair<u32, T>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>,
            pair<u32, T>,
        >,
    >,
    __arg1: *mut u32,
    __arg2: *mut T,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
        __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_33a4d::<
        __hash_value_type<u32, T>,
        __unordered_map_hasher<u32, pair<u32, T>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>,
        __unordered_map_equal<u32, pair<u32, T>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>,
        allocator<pair<u32, T>>,
        *mut u32,
        *mut T,
        __Cr___hash_table_761e3<
            __hash_value_type<u32, T>,
            __unordered_map_hasher<u32, pair<u32, T>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>,
            __unordered_map_equal<u32, pair<u32, T>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>,
            pair<u32, T>,
        >,
    >::call_u32_ref_u32_ref_T_const(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_u32_ref_T_68_20523<_Arg2: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<u32, _Arg2>,
        __map_value_compare<u32, pair<u32, _Arg2>, __Cr_less_755af<u32>>,
        allocator<pair<u32, _Arg2>>,
        *mut u32,
        _Arg2,
        __Cr___tree_16ad7<
            __value_type<u32, _Arg2>,
            __map_value_compare<u32, pair<u32, _Arg2>, __Cr_less_755af<u32>>,
            allocator<pair<u32, _Arg2>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<u32, _Arg2>,
        __map_value_compare<u32, pair<u32, _Arg2>, __Cr_less_755af<u32>>,
        allocator<pair<u32, _Arg2>>,
        *mut u32,
        _Arg2,
        __Cr___tree_16ad7<
            __value_type<u32, _Arg2>,
            __map_value_compare<u32, pair<u32, _Arg2>, __Cr_less_755af<u32>>,
            allocator<pair<u32, _Arg2>>,
        >,
    >,
    __arg1: *mut u32,
    __arg2: *mut _Arg2,
) -> pair<
    __tree_iterator<__value_type<u32, _Arg2>, *mut __Cr___tree_node_51565<__value_type<u32, _Arg2>, pair<u32, _Arg2>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_51565<__value_type<u32, _Arg2>, pair<u32, _Arg2>>,
        __tree_node_destructor<allocator<__Cr___tree_node_51565<__value_type<u32, _Arg2>, pair<u32, _Arg2>>>>,
        __Cr___tree_node_51565<__value_type<u32, _Arg2>, pair<u32, _Arg2>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_f72ff::<
        __value_type<u32, _Arg2>,
        __map_value_compare<u32, pair<u32, _Arg2>, __Cr_less_755af<u32>>,
        allocator<pair<u32, _Arg2>>,
        *mut u32,
        _Arg2,
        __Cr___tree_16ad7<
            __value_type<u32, _Arg2>,
            __map_value_compare<u32, pair<u32, _Arg2>, __Cr_less_755af<u32>>,
            allocator<pair<u32, _Arg2>>,
        >,
    >::call_u32_ref_u32_ref_T_const(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_usize_ref_T_68_214d9<T: Copy, _Arg1: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
        allocator<pair<usize, T>>,
        _Arg1,
        *mut T,
        __Cr___hash_table_761e3<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
            pair<usize, T>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
        allocator<pair<usize, T>>,
        _Arg1,
        *mut T,
        __Cr___hash_table_761e3<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
            pair<usize, T>,
        >,
    >,
    __arg1: *mut usize,
    __arg2: *mut T,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_33a4d::<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
        allocator<pair<usize, T>>,
        _Arg1,
        *mut T,
        __Cr___hash_table_761e3<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
            pair<usize, T>,
        >,
    >::call_usize_ref_usize_ref_T_const(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl___priority_tag_1_Lambda_Lambda_usize_ref_JitPag<_Arg1: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<usize, *mut ThreadIsolation_JitPage>,
        __map_value_compare_usize_a947,
        ThreadIsolation_StlAllocator_pair_const_usize_JitPage_ptr,
        _Arg1,
        *mut *mut ThreadIsolation_JitPage,
        __tree_9fc5,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<usize, *mut ThreadIsolation_JitPage>,
        __map_value_compare_usize_a947,
        ThreadIsolation_StlAllocator_pair_const_usize_JitPage_ptr,
        _Arg1,
        *mut *mut ThreadIsolation_JitPage,
        __tree_9fc5,
    >,
    __arg1: *mut usize,
    __arg2: *mut *mut ThreadIsolation_JitPage,
) -> pair<__tree_iterator_1fab, bool> {
    __Cr___tree___emplace_unique_Lambda_1078_f72ff::<
        __value_type<usize, *mut ThreadIsolation_JitPage>,
        __map_value_compare_usize_a947,
        ThreadIsolation_StlAllocator_pair_const_usize_JitPage_ptr,
        _Arg1,
        *mut *mut ThreadIsolation_JitPage,
        __tree_9fc5,
    >::call_usize_ref_usize_ref_JitPage_ptr_ref_const(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_usize_ref_T_68_57691<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<usize, *mut T>,
        __map_value_compare<usize, pair<usize, *mut T>, __Cr_less_755af<usize>>,
        ZoneAllocator<pair<usize, *mut T>>,
        *mut usize,
        *mut *mut T,
        __Cr___tree_07227<
            __value_type<usize, *mut T>,
            __map_value_compare<usize, pair<usize, *mut T>, __Cr_less_755af<usize>>,
            ZoneAllocator<pair<usize, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<usize, *mut T>,
        __map_value_compare<usize, pair<usize, *mut T>, __Cr_less_755af<usize>>,
        ZoneAllocator<pair<usize, *mut T>>,
        *mut usize,
        *mut *mut T,
        __Cr___tree_07227<
            __value_type<usize, *mut T>,
            __map_value_compare<usize, pair<usize, *mut T>, __Cr_less_755af<usize>>,
            ZoneAllocator<pair<usize, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>>,
        >,
    >,
    __arg1: *mut usize,
    __arg2: *mut *mut T,
) -> pair<
    __tree_iterator<
        __value_type<usize, *mut T>,
        *mut __Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>>>,
        __Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_f72ff::<
        __value_type<usize, *mut T>,
        __map_value_compare<usize, pair<usize, *mut T>, __Cr_less_755af<usize>>,
        ZoneAllocator<pair<usize, *mut T>>,
        *mut usize,
        *mut *mut T,
        __Cr___tree_07227<
            __value_type<usize, *mut T>,
            __map_value_compare<usize, pair<usize, *mut T>, __Cr_less_755af<usize>>,
            ZoneAllocator<pair<usize, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>>,
        >,
    >::call_usize_ref_usize_ref_T_const(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_Builtin_ref<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        __unordered_map_hasher<
            Builtin,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
            __Cr_hash_27b25<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            Builtin,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
            __Cr_equal_to_7c429<i32>,
            __Cr_hash_27b25<i32>,
        >,
        allocator<pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>>,
        *mut Builtin,
        __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
        __Cr___hash_table_761e3<
            __hash_value_type<
                Builtin,
                __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            >,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        __unordered_map_hasher<
            Builtin,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
            __Cr_hash_27b25<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            Builtin,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
            __Cr_equal_to_7c429<i32>,
            __Cr_hash_27b25<i32>,
        >,
        allocator<pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>>,
        *mut Builtin,
        __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
        __Cr___hash_table_761e3<
            __hash_value_type<
                Builtin,
                __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            >,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        >,
    >,
    __arg1: *mut Builtin,
    __arg2: *mut __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<
                Builtin,
                __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            >,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<
                Builtin,
                __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            >,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<
                        Builtin,
                        __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
                    >,
                    pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<
                Builtin,
                __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            >,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        >,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_33a4d::<
        __hash_value_type<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        __unordered_map_hasher<
            Builtin,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
            __Cr_hash_27b25<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            Builtin,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
            __Cr_equal_to_7c429<i32>,
            __Cr_hash_27b25<i32>,
        >,
        allocator<pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>>,
        *mut Builtin,
        __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
        __Cr___hash_table_761e3<
            __hash_value_type<
                Builtin,
                __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            >,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        >,
    >::call_Builtin_ref_Builtin_ref_T_const(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "unittests")]
pub unsafe fn __try_key_extraction_impl_MachineRepresentation_ref<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        __map_value_compare<
            MachineRepresentation,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_less_755af<u8>,
        >,
        allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        *mut MachineRepresentation,
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr___tree_16ad7<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                MachineRepresentation,
                pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<u8>,
            >,
            allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        __map_value_compare<
            MachineRepresentation,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_less_755af<u8>,
        >,
        allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        *mut MachineRepresentation,
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr___tree_16ad7<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                MachineRepresentation,
                pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<u8>,
            >,
            allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >,
    __arg1: *mut MachineRepresentation,
    __arg2: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> pair<
    __tree_iterator<
        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        *mut __Cr___tree_node_c55ed<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                    pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_f72ff::<
        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        __map_value_compare<
            MachineRepresentation,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_less_755af<u8>,
        >,
        allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        *mut MachineRepresentation,
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr___tree_16ad7<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                MachineRepresentation,
                pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<u8>,
            >,
            allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >::__Cr_call_MachineRepresentation_ref_MachineRepresentation_d8f93(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_T_68_8dfed<T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, U>>,
        *mut *mut T,
        *mut U,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, U>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, U>>,
        *mut *mut T,
        *mut U,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, U>,
        >,
    >,
    __arg1: *mut *mut T,
    __arg2: *mut U,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>,
        __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_33a4d::<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, U>>,
        *mut *mut T,
        *mut U,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, U>,
        >,
    >::__Cr_call_T_T_T_const_72405(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_Tagged_HeapObjec_22697<
    T: Copy,
    _Arg1: Copy,
>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<Tagged_HeapObject, T>,
        __unordered_map_hasher<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_Hasher, Object_KeyEqualSafe>,
        __unordered_map_equal<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_KeyEqualSafe, Object_Hasher>,
        allocator<pair<Tagged_HeapObject, T>>,
        _Arg1,
        *mut T,
        __Cr___hash_table_761e3<
            __hash_value_type<Tagged_HeapObject, T>,
            __unordered_map_hasher<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_Hasher, Object_KeyEqualSafe>,
            __unordered_map_equal<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_KeyEqualSafe, Object_Hasher>,
            pair<Tagged_HeapObject, T>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<Tagged_HeapObject, T>,
        __unordered_map_hasher<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_Hasher, Object_KeyEqualSafe>,
        __unordered_map_equal<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_KeyEqualSafe, Object_Hasher>,
        allocator<pair<Tagged_HeapObject, T>>,
        _Arg1,
        *mut T,
        __Cr___hash_table_761e3<
            __hash_value_type<Tagged_HeapObject, T>,
            __unordered_map_hasher<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_Hasher, Object_KeyEqualSafe>,
            __unordered_map_equal<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_KeyEqualSafe, Object_Hasher>,
            pair<Tagged_HeapObject, T>,
        >,
    >,
    __arg1: *mut Tagged_HeapObject,
    __arg2: *mut T,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<Tagged_HeapObject, T>, pair<Tagged_HeapObject, T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<Tagged_HeapObject, T>, pair<Tagged_HeapObject, T>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<Tagged_HeapObject, T>, pair<Tagged_HeapObject, T>>>,
        >,
        __hash_node<__hash_value_type<Tagged_HeapObject, T>, pair<Tagged_HeapObject, T>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_33a4d::<
        __hash_value_type<Tagged_HeapObject, T>,
        __unordered_map_hasher<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_Hasher, Object_KeyEqualSafe>,
        __unordered_map_equal<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_KeyEqualSafe, Object_Hasher>,
        allocator<pair<Tagged_HeapObject, T>>,
        _Arg1,
        *mut T,
        __Cr___hash_table_761e3<
            __hash_value_type<Tagged_HeapObject, T>,
            __unordered_map_hasher<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_Hasher, Object_KeyEqualSafe>,
            __unordered_map_equal<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_KeyEqualSafe, Object_Hasher>,
            pair<Tagged_HeapObject, T>,
        >,
    >::call_Tagged_HeapObject_ref_Tagged_HeapObject_ref_T_c(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_Tagged_HeapObjec_94389<_Arg1: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo>,
        __unordered_map_hasher_c9dc,
        __unordered_map_equal_6fa2,
        allocator_02e6,
        _Arg1,
        V8HeapExplorer_NativeContextTagInfo,
        __hash_table_485b,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo>,
        __unordered_map_hasher_c9dc,
        __unordered_map_equal_6fa2,
        allocator_02e6,
        _Arg1,
        V8HeapExplorer_NativeContextTagInfo,
        __hash_table_485b,
    >,
    __arg1: *mut Tagged_HeapObject,
    __arg2: *mut V8HeapExplorer_NativeContextTagInfo,
) -> pair_1fb2 {
    __Cr___hash_table___emplace_unique_Lambda_792_33a4d::<
        __hash_value_type<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo>,
        __unordered_map_hasher_c9dc,
        __unordered_map_equal_6fa2,
        allocator_02e6,
        _Arg1,
        V8HeapExplorer_NativeContextTagInfo,
        __hash_table_485b,
    >::call_Tagged_HeapObject_ref_Tagged_HeapObject_ref_Nat(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_HeapObjectRef_ref<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<HeapObjectRef, *mut T>,
        __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut T>, __Cr_less_755af<HeapObjectRef>>,
        ZoneAllocator<pair<HeapObjectRef, *mut T>>,
        *mut HeapObjectRef,
        *mut *mut T,
        __Cr___tree_07227<
            __value_type<HeapObjectRef, *mut T>,
            __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut T>, __Cr_less_755af<HeapObjectRef>>,
            ZoneAllocator<pair<HeapObjectRef, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<HeapObjectRef, *mut T>,
        __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut T>, __Cr_less_755af<HeapObjectRef>>,
        ZoneAllocator<pair<HeapObjectRef, *mut T>>,
        *mut HeapObjectRef,
        *mut *mut T,
        __Cr___tree_07227<
            __value_type<HeapObjectRef, *mut T>,
            __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut T>, __Cr_less_755af<HeapObjectRef>>,
            ZoneAllocator<pair<HeapObjectRef, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>>,
        >,
    >,
    __arg1: *mut HeapObjectRef,
    __arg2: *mut *mut T,
) -> pair<
    __tree_iterator<
        __value_type<HeapObjectRef, *mut T>,
        *mut __Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>,
        __tree_node_destructor<
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>>,
        >,
        __Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_f72ff::<
        __value_type<HeapObjectRef, *mut T>,
        __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut T>, __Cr_less_755af<HeapObjectRef>>,
        ZoneAllocator<pair<HeapObjectRef, *mut T>>,
        *mut HeapObjectRef,
        *mut *mut T,
        __Cr___tree_07227<
            __value_type<HeapObjectRef, *mut T>,
            __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut T>, __Cr_less_755af<HeapObjectRef>>,
            ZoneAllocator<pair<HeapObjectRef, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>>,
        >,
    >::call_HeapObjectRef_ref(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_T_68_53a1b<
    T: Copy,
    U: Copy,
    V: Copy,
    _Arg2: Copy,
>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        *mut V,
        _Arg2,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        *mut V,
        _Arg2,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >,
    __arg1: *mut *mut T,
    __arg2: *mut U,
) -> pair<
    __tree_iterator<__value_type<*mut T, U>, *mut __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>>,
        __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_f72ff::<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        *mut V,
        _Arg2,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >::__Cr_call_T_T_T_const_69f45(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_impl_Node_ptr_ref<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<*mut Node, T>,
        __map_value_compare<*mut Node, pair<*mut Node, T>, __Cr_less_755af<*mut Node>>,
        ZoneAllocator<pair<*mut Node, T>>,
        *const *mut Node,
        *const T,
        __Cr___tree_07227<
            __value_type<*mut Node, T>,
            __map_value_compare<*mut Node, pair<*mut Node, T>, __Cr_less_755af<*mut Node>>,
            ZoneAllocator<pair<*mut Node, T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut Node, T>, pair<*mut Node, T>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<*mut Node, T>,
        __map_value_compare<*mut Node, pair<*mut Node, T>, __Cr_less_755af<*mut Node>>,
        ZoneAllocator<pair<*mut Node, T>>,
        *const *mut Node,
        *const T,
        __Cr___tree_07227<
            __value_type<*mut Node, T>,
            __map_value_compare<*mut Node, pair<*mut Node, T>, __Cr_less_755af<*mut Node>>,
            ZoneAllocator<pair<*mut Node, T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut Node, T>, pair<*mut Node, T>>>,
        >,
    >,
    __arg1: *const *mut Node,
    __arg2: *const T,
) -> pair<
    __tree_iterator<
        __value_type<*mut Node, T>,
        *mut __Cr___tree_node_c55ed<__value_type<*mut Node, T>, pair<*mut Node, T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<*mut Node, T>, pair<*mut Node, T>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut Node, T>, pair<*mut Node, T>>>>,
        __Cr___tree_node_c55ed<__value_type<*mut Node, T>, pair<*mut Node, T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_f72ff::<
        __value_type<*mut Node, T>,
        __map_value_compare<*mut Node, pair<*mut Node, T>, __Cr_less_755af<*mut Node>>,
        ZoneAllocator<pair<*mut Node, T>>,
        *const *mut Node,
        *const T,
        __Cr___tree_07227<
            __value_type<*mut Node, T>,
            __map_value_compare<*mut Node, pair<*mut Node, T>, __Cr_less_755af<*mut Node>>,
            ZoneAllocator<pair<*mut Node, T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut Node, T>, pair<*mut Node, T>>>,
        >,
    >::call_Node_ptr_ref_Node_ptr_ref_T_const(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_T_68_62203<T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        *const *mut T,
        *mut U,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        *const *mut T,
        *mut U,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >,
    __arg1: *const *mut T,
    __arg2: *mut U,
) -> pair<
    __tree_iterator<__value_type<*mut T, U>, *mut __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>>,
        __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_f72ff::<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        *const *mut T,
        *mut U,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >::__Cr_call_T_T_T_const_94673(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_OpIndex_ref_T_68_8eb2d<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<OpIndex, ZoneVector<*mut T>>,
        __unordered_map_hasher<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            crate::src::base::hashing::hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
        >,
        __unordered_map_equal<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            __Cr_equal_to_7c429<OpIndex>,
            crate::src::base::hashing::hash<OpIndex>,
        >,
        ZoneAllocator<pair<OpIndex, ZoneVector<*mut T>>>,
        *const OpIndex,
        ZoneVector<*mut T>,
        __Cr___hash_table_51e7d<
            __hash_value_type<OpIndex, ZoneVector<*mut T>>,
            __unordered_map_hasher<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                crate::src::base::hashing::hash<OpIndex>,
                __Cr_equal_to_7c429<OpIndex>,
            >,
            __unordered_map_equal<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                __Cr_equal_to_7c429<OpIndex>,
                crate::src::base::hashing::hash<OpIndex>,
            >,
            pair<OpIndex, ZoneVector<*mut T>>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<OpIndex, ZoneVector<*mut T>>,
        __unordered_map_hasher<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            crate::src::base::hashing::hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
        >,
        __unordered_map_equal<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            __Cr_equal_to_7c429<OpIndex>,
            crate::src::base::hashing::hash<OpIndex>,
        >,
        ZoneAllocator<pair<OpIndex, ZoneVector<*mut T>>>,
        *const OpIndex,
        ZoneVector<*mut T>,
        __Cr___hash_table_51e7d<
            __hash_value_type<OpIndex, ZoneVector<*mut T>>,
            __unordered_map_hasher<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                crate::src::base::hashing::hash<OpIndex>,
                __Cr_equal_to_7c429<OpIndex>,
            >,
            __unordered_map_equal<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                __Cr_equal_to_7c429<OpIndex>,
                crate::src::base::hashing::hash<OpIndex>,
            >,
            pair<OpIndex, ZoneVector<*mut T>>,
        >,
    >,
    __arg1: *const OpIndex,
    __arg2: *mut ZoneVector<*mut T>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
        __hash_node_destructor<
            ZoneAllocator<
                __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >,
        >,
        __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_33a4d::<
        __hash_value_type<OpIndex, ZoneVector<*mut T>>,
        __unordered_map_hasher<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            crate::src::base::hashing::hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
        >,
        __unordered_map_equal<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            __Cr_equal_to_7c429<OpIndex>,
            crate::src::base::hashing::hash<OpIndex>,
        >,
        ZoneAllocator<pair<OpIndex, ZoneVector<*mut T>>>,
        *const OpIndex,
        ZoneVector<*mut T>,
        __Cr___hash_table_51e7d<
            __hash_value_type<OpIndex, ZoneVector<*mut T>>,
            __unordered_map_hasher<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                crate::src::base::hashing::hash<OpIndex>,
                __Cr_equal_to_7c429<OpIndex>,
            >,
            __unordered_map_equal<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                __Cr_equal_to_7c429<OpIndex>,
                crate::src::base::hashing::hash<OpIndex>,
            >,
            pair<OpIndex, ZoneVector<*mut T>>,
        >,
    >::__Cr_call_OpIndex_ref_OpIndex_ref_T_const_bb49d(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_OpIndex_ref_T_68_1f851<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<OpIndex, ZoneVector<*mut T>>,
        __unordered_map_hasher<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            crate::src::base::hashing::hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
        >,
        __unordered_map_equal<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            __Cr_equal_to_7c429<OpIndex>,
            crate::src::base::hashing::hash<OpIndex>,
        >,
        ZoneAllocator<pair<OpIndex, ZoneVector<*mut T>>>,
        *mut OpIndex,
        ZoneVector<*mut T>,
        __Cr___hash_table_51e7d<
            __hash_value_type<OpIndex, ZoneVector<*mut T>>,
            __unordered_map_hasher<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                crate::src::base::hashing::hash<OpIndex>,
                __Cr_equal_to_7c429<OpIndex>,
            >,
            __unordered_map_equal<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                __Cr_equal_to_7c429<OpIndex>,
                crate::src::base::hashing::hash<OpIndex>,
            >,
            pair<OpIndex, ZoneVector<*mut T>>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<OpIndex, ZoneVector<*mut T>>,
        __unordered_map_hasher<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            crate::src::base::hashing::hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
        >,
        __unordered_map_equal<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            __Cr_equal_to_7c429<OpIndex>,
            crate::src::base::hashing::hash<OpIndex>,
        >,
        ZoneAllocator<pair<OpIndex, ZoneVector<*mut T>>>,
        *mut OpIndex,
        ZoneVector<*mut T>,
        __Cr___hash_table_51e7d<
            __hash_value_type<OpIndex, ZoneVector<*mut T>>,
            __unordered_map_hasher<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                crate::src::base::hashing::hash<OpIndex>,
                __Cr_equal_to_7c429<OpIndex>,
            >,
            __unordered_map_equal<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                __Cr_equal_to_7c429<OpIndex>,
                crate::src::base::hashing::hash<OpIndex>,
            >,
            pair<OpIndex, ZoneVector<*mut T>>,
        >,
    >,
    __arg1: *mut OpIndex,
    __arg2: *mut ZoneVector<*mut T>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
        __hash_node_destructor<
            ZoneAllocator<
                __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >,
        >,
        __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_33a4d::<
        __hash_value_type<OpIndex, ZoneVector<*mut T>>,
        __unordered_map_hasher<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            crate::src::base::hashing::hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
        >,
        __unordered_map_equal<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            __Cr_equal_to_7c429<OpIndex>,
            crate::src::base::hashing::hash<OpIndex>,
        >,
        ZoneAllocator<pair<OpIndex, ZoneVector<*mut T>>>,
        *mut OpIndex,
        ZoneVector<*mut T>,
        __Cr___hash_table_51e7d<
            __hash_value_type<OpIndex, ZoneVector<*mut T>>,
            __unordered_map_hasher<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                crate::src::base::hashing::hash<OpIndex>,
                __Cr_equal_to_7c429<OpIndex>,
            >,
            __unordered_map_equal<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                __Cr_equal_to_7c429<OpIndex>,
                crate::src::base::hashing::hash<OpIndex>,
            >,
            pair<OpIndex, ZoneVector<*mut T>>,
        >,
    >::__Cr_call_OpIndex_ref_OpIndex_ref_T_const_0baef(&raw const __with_key, __arg1, __arg1, __arg2)
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_fcf15<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<*const T, OpIndex>,
        __unordered_map_hasher<
            *const T,
            pair<*const T, OpIndex>,
            crate::src::base::hashing::hash<*const T>,
            __Cr_equal_to_7c429<*const T>,
        >,
        __unordered_map_equal<
            *const T,
            pair<*const T, OpIndex>,
            __Cr_equal_to_7c429<*const T>,
            crate::src::base::hashing::hash<*const T>,
        >,
        ZoneAllocator<pair<*const T, OpIndex>>,
        __Cr_tuple_39ed7<*const *const T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_51e7d<
            __hash_value_type<*const T, OpIndex>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, OpIndex>,
                crate::src::base::hashing::hash<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, OpIndex>,
                __Cr_equal_to_7c429<*const T>,
                crate::src::base::hashing::hash<*const T>,
            >,
            pair<*const T, OpIndex>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<*const T, OpIndex>,
        __unordered_map_hasher<
            *const T,
            pair<*const T, OpIndex>,
            crate::src::base::hashing::hash<*const T>,
            __Cr_equal_to_7c429<*const T>,
        >,
        __unordered_map_equal<
            *const T,
            pair<*const T, OpIndex>,
            __Cr_equal_to_7c429<*const T>,
            crate::src::base::hashing::hash<*const T>,
        >,
        ZoneAllocator<pair<*const T, OpIndex>>,
        __Cr_tuple_39ed7<*const *const T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_51e7d<
            __hash_value_type<*const T, OpIndex>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, OpIndex>,
                crate::src::base::hashing::hash<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, OpIndex>,
                __Cr_equal_to_7c429<*const T>,
                crate::src::base::hashing::hash<*const T>,
            >,
            pair<*const T, OpIndex>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const *const T>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>>,
        __hash_node_destructor<
            ZoneAllocator<__hash_node<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>>>,
        >,
        __hash_node<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_2493f::<
        __hash_value_type<*const T, OpIndex>,
        __unordered_map_hasher<
            *const T,
            pair<*const T, OpIndex>,
            crate::src::base::hashing::hash<*const T>,
            __Cr_equal_to_7c429<*const T>,
        >,
        __unordered_map_equal<
            *const T,
            pair<*const T, OpIndex>,
            __Cr_equal_to_7c429<*const T>,
            crate::src::base::hashing::hash<*const T>,
        >,
        ZoneAllocator<pair<*const T, OpIndex>>,
        __Cr_tuple_39ed7<*const *const T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_51e7d<
            __hash_value_type<*const T, OpIndex>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, OpIndex>,
                crate::src::base::hashing::hash<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, OpIndex>,
                __Cr_equal_to_7c429<*const T>,
                crate::src::base::hashing::hash<*const T>,
            >,
            pair<*const T, OpIndex>,
        >,
    >::__Cr_call_T_piecewise_construct_t_ref_T_tuple_ref_const_693f1(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const *const T>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_2997b<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<*const T, *const BasicBlock>,
        __unordered_map_hasher<
            *const T,
            pair<*const T, *const BasicBlock>,
            __Cr_hash_1c9ed<*const T>,
            __Cr_equal_to_7c429<*const T>,
        >,
        __unordered_map_equal<
            *const T,
            pair<*const T, *const BasicBlock>,
            __Cr_equal_to_7c429<*const T>,
            __Cr_hash_1c9ed<*const T>,
        >,
        allocator<pair<*const T, *const BasicBlock>>,
        __Cr_tuple_39ed7<*const *const T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*const T, *const BasicBlock>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, *const BasicBlock>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, *const BasicBlock>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, *const BasicBlock>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<*const T, *const BasicBlock>,
        __unordered_map_hasher<
            *const T,
            pair<*const T, *const BasicBlock>,
            __Cr_hash_1c9ed<*const T>,
            __Cr_equal_to_7c429<*const T>,
        >,
        __unordered_map_equal<
            *const T,
            pair<*const T, *const BasicBlock>,
            __Cr_equal_to_7c429<*const T>,
            __Cr_hash_1c9ed<*const T>,
        >,
        allocator<pair<*const T, *const BasicBlock>>,
        __Cr_tuple_39ed7<*const *const T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*const T, *const BasicBlock>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, *const BasicBlock>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, *const BasicBlock>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, *const BasicBlock>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const *const T>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<
    __hash_iterator<
        *mut __hash_node<__hash_value_type<*const T, *const BasicBlock>, pair<*const T, *const BasicBlock>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*const T, *const BasicBlock>, pair<*const T, *const BasicBlock>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<*const T, *const BasicBlock>, pair<*const T, *const BasicBlock>>>,
        >,
        __hash_node<__hash_value_type<*const T, *const BasicBlock>, pair<*const T, *const BasicBlock>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_2493f::<
        __hash_value_type<*const T, *const BasicBlock>,
        __unordered_map_hasher<
            *const T,
            pair<*const T, *const BasicBlock>,
            __Cr_hash_1c9ed<*const T>,
            __Cr_equal_to_7c429<*const T>,
        >,
        __unordered_map_equal<
            *const T,
            pair<*const T, *const BasicBlock>,
            __Cr_equal_to_7c429<*const T>,
            __Cr_hash_1c9ed<*const T>,
        >,
        allocator<pair<*const T, *const BasicBlock>>,
        __Cr_tuple_39ed7<*const *const T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*const T, *const BasicBlock>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, *const BasicBlock>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, *const BasicBlock>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, *const BasicBlock>,
        >,
    >::__Cr_call_T_piecewise_construct_t_ref_T_tuple_ref_const_594ff(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const *const T>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_de7cf<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            *const BasicBlock,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_hash_1c9ed<*const BasicBlock>,
            __Cr_equal_to_7c429<*const BasicBlock>,
        >,
        __unordered_map_equal<
            *const BasicBlock,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<*const BasicBlock>,
            __Cr_hash_1c9ed<*const BasicBlock>,
        >,
        allocator<pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const *const BasicBlock>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                *const BasicBlock,
                pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_1c9ed<*const BasicBlock>,
                __Cr_equal_to_7c429<*const BasicBlock>,
            >,
            __unordered_map_equal<
                *const BasicBlock,
                pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<*const BasicBlock>,
                __Cr_hash_1c9ed<*const BasicBlock>,
            >,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            *const BasicBlock,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_hash_1c9ed<*const BasicBlock>,
            __Cr_equal_to_7c429<*const BasicBlock>,
        >,
        __unordered_map_equal<
            *const BasicBlock,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<*const BasicBlock>,
            __Cr_hash_1c9ed<*const BasicBlock>,
        >,
        allocator<pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const *const BasicBlock>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                *const BasicBlock,
                pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_1c9ed<*const BasicBlock>,
                __Cr_equal_to_7c429<*const BasicBlock>,
            >,
            __unordered_map_equal<
                *const BasicBlock,
                pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<*const BasicBlock>,
                __Cr_hash_1c9ed<*const BasicBlock>,
            >,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const *const BasicBlock>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                    pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_2493f::<
        __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            *const BasicBlock,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_hash_1c9ed<*const BasicBlock>,
            __Cr_equal_to_7c429<*const BasicBlock>,
        >,
        __unordered_map_equal<
            *const BasicBlock,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<*const BasicBlock>,
            __Cr_hash_1c9ed<*const BasicBlock>,
        >,
        allocator<pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const *const BasicBlock>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                *const BasicBlock,
                pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_1c9ed<*const BasicBlock>,
                __Cr_equal_to_7c429<*const BasicBlock>,
            >,
            __unordered_map_equal<
                *const BasicBlock,
                pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<*const BasicBlock>,
                __Cr_hash_1c9ed<*const BasicBlock>,
            >,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >::__Cr_call_BasicBlock_ptr_ref_piecewise_construct_t_ref_tu_49dd9(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const *const BasicBlock>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_881c9<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<*const T, i32>,
        __unordered_map_hasher<*const T, pair<*const T, i32>, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>>,
        __unordered_map_equal<*const T, pair<*const T, i32>, __Cr_equal_to_7c429<*const T>, __Cr_hash_1c9ed<*const T>>,
        allocator<pair<*const T, i32>>,
        __Cr_tuple_39ed7<*const *const T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*const T, i32>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, i32>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, i32>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, i32>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<*const T, i32>,
        __unordered_map_hasher<*const T, pair<*const T, i32>, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>>,
        __unordered_map_equal<*const T, pair<*const T, i32>, __Cr_equal_to_7c429<*const T>, __Cr_hash_1c9ed<*const T>>,
        allocator<pair<*const T, i32>>,
        __Cr_tuple_39ed7<*const *const T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*const T, i32>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, i32>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, i32>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, i32>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const *const T>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, i32>, pair<*const T, i32>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*const T, i32>, pair<*const T, i32>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*const T, i32>, pair<*const T, i32>>>>,
        __hash_node<__hash_value_type<*const T, i32>, pair<*const T, i32>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_2493f::<
        __hash_value_type<*const T, i32>,
        __unordered_map_hasher<*const T, pair<*const T, i32>, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>>,
        __unordered_map_equal<*const T, pair<*const T, i32>, __Cr_equal_to_7c429<*const T>, __Cr_hash_1c9ed<*const T>>,
        allocator<pair<*const T, i32>>,
        __Cr_tuple_39ed7<*const *const T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*const T, i32>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, i32>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, i32>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, i32>,
        >,
    >::__Cr_call_T_piecewise_construct_t_ref_T_tuple_ref_const_94bb3(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const *const T>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_f4519<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<i32, shared_ptr<T, *mut T>>,
        __unordered_map_hasher<i32, pair<i32, shared_ptr<T, *mut T>>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
        __unordered_map_equal<i32, pair<i32, shared_ptr<T, *mut T>>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
        allocator<pair<i32, shared_ptr<T, *mut T>>>,
        __Cr_tuple_39ed7<*const i32>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, shared_ptr<T, *mut T>>,
            __unordered_map_hasher<
                i32,
                pair<i32, shared_ptr<T, *mut T>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, shared_ptr<T, *mut T>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, shared_ptr<T, *mut T>>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<i32, shared_ptr<T, *mut T>>,
        __unordered_map_hasher<i32, pair<i32, shared_ptr<T, *mut T>>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
        __unordered_map_equal<i32, pair<i32, shared_ptr<T, *mut T>>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
        allocator<pair<i32, shared_ptr<T, *mut T>>>,
        __Cr_tuple_39ed7<*const i32>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, shared_ptr<T, *mut T>>,
            __unordered_map_hasher<
                i32,
                pair<i32, shared_ptr<T, *mut T>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, shared_ptr<T, *mut T>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, shared_ptr<T, *mut T>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const i32>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<
    __hash_iterator<*mut __hash_node<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>>>,
        >,
        __hash_node<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_2493f::<
        __hash_value_type<i32, shared_ptr<T, *mut T>>,
        __unordered_map_hasher<i32, pair<i32, shared_ptr<T, *mut T>>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
        __unordered_map_equal<i32, pair<i32, shared_ptr<T, *mut T>>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
        allocator<pair<i32, shared_ptr<T, *mut T>>>,
        __Cr_tuple_39ed7<*const i32>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, shared_ptr<T, *mut T>>,
            __unordered_map_hasher<
                i32,
                pair<i32, shared_ptr<T, *mut T>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, shared_ptr<T, *mut T>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, shared_ptr<T, *mut T>>,
        >,
    >::__Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_7e7c7(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const i32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_c0575<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<i32, Handle<T>>,
        __unordered_map_hasher<i32, pair<i32, Handle<T>>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
        __unordered_map_equal<i32, pair<i32, Handle<T>>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
        allocator<pair<i32, Handle<T>>>,
        __Cr_tuple_39ed7<*mut i32>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, Handle<T>>,
            __unordered_map_hasher<i32, pair<i32, Handle<T>>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            __unordered_map_equal<i32, pair<i32, Handle<T>>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
            pair<i32, Handle<T>>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<i32, Handle<T>>,
        __unordered_map_hasher<i32, pair<i32, Handle<T>>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
        __unordered_map_equal<i32, pair<i32, Handle<T>>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
        allocator<pair<i32, Handle<T>>>,
        __Cr_tuple_39ed7<*mut i32>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, Handle<T>>,
            __unordered_map_hasher<i32, pair<i32, Handle<T>>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            __unordered_map_equal<i32, pair<i32, Handle<T>>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
            pair<i32, Handle<T>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*mut i32>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>>>,
        __hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_2493f::<
        __hash_value_type<i32, Handle<T>>,
        __unordered_map_hasher<i32, pair<i32, Handle<T>>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
        __unordered_map_equal<i32, pair<i32, Handle<T>>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
        allocator<pair<i32, Handle<T>>>,
        __Cr_tuple_39ed7<*mut i32>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, Handle<T>>,
            __unordered_map_hasher<i32, pair<i32, Handle<T>>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            __unordered_map_equal<i32, pair<i32, Handle<T>>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
            pair<i32, Handle<T>>,
        >,
    >::__Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_2d7d7(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut i32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_0402f<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        allocator<pair<i32, *mut T>>,
        __Cr_tuple_39ed7<*const i32>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            allocator<pair<i32, *mut T>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        allocator<pair<i32, *mut T>>,
        __Cr_tuple_39ed7<*const i32>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            allocator<pair<i32, *mut T>>,
        >,
    >,
    __pc: piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const i32>,
    __tuple2: __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<i32, *mut T>,
        *mut __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>>,
        __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba33b::<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        allocator<pair<i32, *mut T>>,
        __Cr_tuple_39ed7<*const i32>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            allocator<pair<i32, *mut T>>,
        >,
    >::__Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_ed151(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const i32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_cdc4b<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, *mut T>>,
        __Cr_tuple_39ed7<*const i32>,
        __Cr_tuple_ae173,
        __Cr___tree_07227<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, *mut T>>,
        __Cr_tuple_39ed7<*const i32>,
        __Cr_tuple_ae173,
        __Cr___tree_07227<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const i32>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<i32, *mut T>,
        *mut __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>>,
        __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba33b::<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, *mut T>>,
        __Cr_tuple_39ed7<*const i32>,
        __Cr_tuple_ae173,
        __Cr___tree_07227<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>,
        >,
    >::__Cr_call_i32_ref_piecewise_construct_t_ref_tuple_i32_ref_7f2b9(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const i32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_444eb(
    p1: __priority_tag_1,
    __with_key: __hash_table_c338___emplace_unique_0c33_Lambda_792,
    p3: __hash_table_c338___emplace_unique_0c33_Lambda_841,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const string>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair_ea30 {
    __hash_table_c338___emplace_unique_0c33_Lambda_792::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_1f10d(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const string>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_2146d<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
        __unordered_map_hasher<
            string,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
            hash_string,
            __Cr_equal_to_7c429<string>,
        >,
        __unordered_map_equal<
            string,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
            __Cr_equal_to_7c429<string>,
            hash_string,
        >,
        allocator<pair<string, __Cr_optional_15d95<*mut Binding<T>>>>,
        __Cr_tuple_39ed7<*const string>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
            __unordered_map_hasher<
                string,
                pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
                hash_string,
                __Cr_equal_to_7c429<string>,
            >,
            __unordered_map_equal<
                string,
                pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
                __Cr_equal_to_7c429<string>,
                hash_string,
            >,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
        __unordered_map_hasher<
            string,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
            hash_string,
            __Cr_equal_to_7c429<string>,
        >,
        __unordered_map_equal<
            string,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
            __Cr_equal_to_7c429<string>,
            hash_string,
        >,
        allocator<pair<string, __Cr_optional_15d95<*mut Binding<T>>>>,
        __Cr_tuple_39ed7<*const string>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
            __unordered_map_hasher<
                string,
                pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
                hash_string,
                __Cr_equal_to_7c429<string>,
            >,
            __unordered_map_equal<
                string,
                pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
                __Cr_equal_to_7c429<string>,
                hash_string,
            >,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const string>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
                    pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_2493f::<
        __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
        __unordered_map_hasher<
            string,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
            hash_string,
            __Cr_equal_to_7c429<string>,
        >,
        __unordered_map_equal<
            string,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
            __Cr_equal_to_7c429<string>,
            hash_string,
        >,
        allocator<pair<string, __Cr_optional_15d95<*mut Binding<T>>>>,
        __Cr_tuple_39ed7<*const string>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
            __unordered_map_hasher<
                string,
                pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
                hash_string,
                __Cr_equal_to_7c429<string>,
            >,
            __unordered_map_equal<
                string,
                pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
                __Cr_equal_to_7c429<string>,
                hash_string,
            >,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
        >,
    >::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_03231(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const string>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_d6b89<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<string, *const T>,
        __map_value_compare<string, pair<string, *const T>, __Cr_less_755af<string>>,
        allocator<pair<string, *const T>>,
        __Cr_tuple_39ed7<*const string>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<string, *const T>,
            __map_value_compare<string, pair<string, *const T>, __Cr_less_755af<string>>,
            allocator<pair<string, *const T>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<string, *const T>,
        __map_value_compare<string, pair<string, *const T>, __Cr_less_755af<string>>,
        allocator<pair<string, *const T>>,
        __Cr_tuple_39ed7<*const string>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<string, *const T>,
            __map_value_compare<string, pair<string, *const T>, __Cr_less_755af<string>>,
            allocator<pair<string, *const T>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const string>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<string, *const T>,
        *mut __Cr___tree_node_c55ed<__value_type<string, *const T>, pair<string, *const T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<string, *const T>, pair<string, *const T>>,
        __tree_node_destructor<
            allocator<__Cr___tree_node_c55ed<__value_type<string, *const T>, pair<string, *const T>>>,
        >,
        __Cr___tree_node_c55ed<__value_type<string, *const T>, pair<string, *const T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba33b::<
        __value_type<string, *const T>,
        __map_value_compare<string, pair<string, *const T>, __Cr_less_755af<string>>,
        allocator<pair<string, *const T>>,
        __Cr_tuple_39ed7<*const string>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<string, *const T>,
            __map_value_compare<string, pair<string, *const T>, __Cr_less_755af<string>>,
            allocator<pair<string, *const T>>,
        >,
    >::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_20ac9(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const string>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_a8387<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __map_value_compare<
            string,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_less_755af<string>,
        >,
        allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        __Cr_tuple_39ed7<*const string>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __map_value_compare<
                string,
                pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_less_755af<string>,
            >,
            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __map_value_compare<
            string,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_less_755af<string>,
        >,
        allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        __Cr_tuple_39ed7<*const string>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __map_value_compare<
                string,
                pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_less_755af<string>,
            >,
            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const string>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        *mut __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba33b::<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __map_value_compare<
            string,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_less_755af<string>,
        >,
        allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        __Cr_tuple_39ed7<*const string>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __map_value_compare<
                string,
                pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_less_755af<string>,
            >,
            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >,
    >::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_0e823(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const string>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "unittests")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_daba1<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __map_value_compare<
            string,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_less_755af<string>,
        >,
        allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        __Cr_tuple_39ed7<*mut string>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __map_value_compare<
                string,
                pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_less_755af<string>,
            >,
            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __map_value_compare<
            string,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_less_755af<string>,
        >,
        allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        __Cr_tuple_39ed7<*mut string>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __map_value_compare<
                string,
                pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_less_755af<string>,
            >,
            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*mut string>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        *mut __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba33b::<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __map_value_compare<
            string,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_less_755af<string>,
        >,
        allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        __Cr_tuple_39ed7<*mut string>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __map_value_compare<
                string,
                pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_less_755af<string>,
            >,
            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >,
    >::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_bfdbf(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut string>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_string_a597(
    p1: __priority_tag_1,
    __with_key: __tree_ae29___emplace_unique_c497_Lambda_1078,
    p3: __tree_ae29___emplace_unique_c497_Lambda_1090,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*mut string>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_f3e2, bool> {
    __tree_ae29___emplace_unique_c497_Lambda_1078::__Cr_call_string_ref_piecewise_construct_t_ref_tuple_stri_7a664(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*mut string>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_0e77b<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            u32,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_hash_27b25<u32>,
            __Cr_equal_to_7c429<u32>,
        >,
        __unordered_map_equal<
            u32,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<u32>,
            __Cr_hash_27b25<u32>,
        >,
        allocator<pair<u32, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const u32>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                u32,
                pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_27b25<u32>,
                __Cr_equal_to_7c429<u32>,
            >,
            __unordered_map_equal<
                u32,
                pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<u32>,
                __Cr_hash_27b25<u32>,
            >,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            u32,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_hash_27b25<u32>,
            __Cr_equal_to_7c429<u32>,
        >,
        __unordered_map_equal<
            u32,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<u32>,
            __Cr_hash_27b25<u32>,
        >,
        allocator<pair<u32, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const u32>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                u32,
                pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_27b25<u32>,
                __Cr_equal_to_7c429<u32>,
            >,
            __unordered_map_equal<
                u32,
                pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<u32>,
                __Cr_hash_27b25<u32>,
            >,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const u32>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                    pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_2493f::<
        __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            u32,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_hash_27b25<u32>,
            __Cr_equal_to_7c429<u32>,
        >,
        __unordered_map_equal<
            u32,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<u32>,
            __Cr_hash_27b25<u32>,
        >,
        allocator<pair<u32, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const u32>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                u32,
                pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_27b25<u32>,
                __Cr_equal_to_7c429<u32>,
            >,
            __unordered_map_equal<
                u32,
                pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<u32>,
                __Cr_hash_27b25<u32>,
            >,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >::__Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_ac373(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const u32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_c953d<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
        __map_value_compare<
            u32,
            pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            __Cr_less_755af<u32>,
        >,
        allocator<pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>>,
        __Cr_tuple_39ed7<*const u32>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            __map_value_compare<
                u32,
                pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                __Cr_less_755af<u32>,
            >,
            allocator<pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
        __map_value_compare<
            u32,
            pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            __Cr_less_755af<u32>,
        >,
        allocator<pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>>,
        __Cr_tuple_39ed7<*const u32>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            __map_value_compare<
                u32,
                pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                __Cr_less_755af<u32>,
            >,
            allocator<pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const u32>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
        *mut __Cr___tree_node_c55ed<
            __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                    pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
        >,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba33b::<
        __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
        __map_value_compare<
            u32,
            pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            __Cr_less_755af<u32>,
        >,
        allocator<pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>>,
        __Cr_tuple_39ed7<*const u32>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            __map_value_compare<
                u32,
                pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                __Cr_less_755af<u32>,
            >,
            allocator<pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>>,
        >,
    >::__Cr_call_u32_ref_piecewise_construct_t_ref_tuple_u32_ref_a43d9(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const u32>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_230a1<T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_hash_1c9ed<*mut T>,
            __Cr_equal_to_7c429<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_equal_to_7c429<*mut T>,
            __Cr_hash_1c9ed<*mut T>,
        >,
        allocator<pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>>,
        __Cr_tuple_39ed7<*const *mut T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_hash_1c9ed<*mut T>,
                __Cr_equal_to_7c429<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_equal_to_7c429<*mut T>,
                __Cr_hash_1c9ed<*mut T>,
            >,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_hash_1c9ed<*mut T>,
            __Cr_equal_to_7c429<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_equal_to_7c429<*mut T>,
            __Cr_hash_1c9ed<*mut T>,
        >,
        allocator<pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>>,
        __Cr_tuple_39ed7<*const *mut T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_hash_1c9ed<*mut T>,
                __Cr_equal_to_7c429<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_equal_to_7c429<*mut T>,
                __Cr_hash_1c9ed<*mut T>,
            >,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const *mut T>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                    pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_2493f::<
        __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_hash_1c9ed<*mut T>,
            __Cr_equal_to_7c429<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_equal_to_7c429<*mut T>,
            __Cr_hash_1c9ed<*mut T>,
        >,
        allocator<pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>>,
        __Cr_tuple_39ed7<*const *mut T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_hash_1c9ed<*mut T>,
                __Cr_equal_to_7c429<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_equal_to_7c429<*mut T>,
                __Cr_hash_1c9ed<*mut T>,
            >,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >::__Cr_call_T_piecewise_construct_t_ref_T_tuple_ref_const_961ed(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const *mut T>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_db987<T: Copy, U: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<*mut T, *mut U>,
        __unordered_map_hasher<*mut T, pair<*mut T, *mut U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, *mut U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, *mut U>>,
        __Cr_tuple_39ed7<*const *mut T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, *mut U>,
            __unordered_map_hasher<*mut T, pair<*mut T, *mut U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, *mut U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, *mut U>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<*mut T, *mut U>,
        __unordered_map_hasher<*mut T, pair<*mut T, *mut U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, *mut U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, *mut U>>,
        __Cr_tuple_39ed7<*const *mut T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, *mut U>,
            __unordered_map_hasher<*mut T, pair<*mut T, *mut U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, *mut U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, *mut U>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const *mut T>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, *mut U>, pair<*mut T, *mut U>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*mut T, *mut U>, pair<*mut T, *mut U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, *mut U>, pair<*mut T, *mut U>>>>,
        __hash_node<__hash_value_type<*mut T, *mut U>, pair<*mut T, *mut U>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_2493f::<
        __hash_value_type<*mut T, *mut U>,
        __unordered_map_hasher<*mut T, pair<*mut T, *mut U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, *mut U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, *mut U>>,
        __Cr_tuple_39ed7<*const *mut T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, *mut U>,
            __unordered_map_hasher<*mut T, pair<*mut T, *mut U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, *mut U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, *mut U>,
        >,
    >::__Cr_call_T_piecewise_construct_t_ref_T_tuple_ref_const_1667f(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const *mut T>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "unittests")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_6f3a1<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        __map_value_compare<
            MachineRepresentation,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_less_755af<u8>,
        >,
        allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const u8>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                MachineRepresentation,
                pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<u8>,
            >,
            allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        __map_value_compare<
            MachineRepresentation,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_less_755af<u8>,
        >,
        allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const u8>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                MachineRepresentation,
                pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<u8>,
            >,
            allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const u8>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        *mut __Cr___tree_node_c55ed<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                    pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba33b::<
        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        __map_value_compare<
            MachineRepresentation,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_less_755af<u8>,
        >,
        allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const u8>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                MachineRepresentation,
                pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<u8>,
            >,
            allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >::call_MachineRepresentation_ref(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const MachineRepresentation>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_78453<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<RpoNumber, *mut T>,
        __map_value_compare<RpoNumber, pair<RpoNumber, *mut T>, __Cr_less_755af<RpoNumber>>,
        ZoneAllocator<pair<RpoNumber, *mut T>>,
        __Cr_tuple_39ed7<*const RpoNumber>,
        __Cr_tuple_ae173,
        __Cr___tree_07227<
            __value_type<RpoNumber, *mut T>,
            __map_value_compare<RpoNumber, pair<RpoNumber, *mut T>, __Cr_less_755af<RpoNumber>>,
            ZoneAllocator<pair<RpoNumber, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<RpoNumber, *mut T>, pair<RpoNumber, *mut T>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<RpoNumber, *mut T>,
        __map_value_compare<RpoNumber, pair<RpoNumber, *mut T>, __Cr_less_755af<RpoNumber>>,
        ZoneAllocator<pair<RpoNumber, *mut T>>,
        __Cr_tuple_39ed7<*const RpoNumber>,
        __Cr_tuple_ae173,
        __Cr___tree_07227<
            __value_type<RpoNumber, *mut T>,
            __map_value_compare<RpoNumber, pair<RpoNumber, *mut T>, __Cr_less_755af<RpoNumber>>,
            ZoneAllocator<pair<RpoNumber, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<RpoNumber, *mut T>, pair<RpoNumber, *mut T>>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const RpoNumber>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<RpoNumber, *mut T>,
        *mut __Cr___tree_node_c55ed<__value_type<RpoNumber, *mut T>, pair<RpoNumber, *mut T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<RpoNumber, *mut T>, pair<RpoNumber, *mut T>>,
        __tree_node_destructor<
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<RpoNumber, *mut T>, pair<RpoNumber, *mut T>>>,
        >,
        __Cr___tree_node_c55ed<__value_type<RpoNumber, *mut T>, pair<RpoNumber, *mut T>>,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba33b::<
        __value_type<RpoNumber, *mut T>,
        __map_value_compare<RpoNumber, pair<RpoNumber, *mut T>, __Cr_less_755af<RpoNumber>>,
        ZoneAllocator<pair<RpoNumber, *mut T>>,
        __Cr_tuple_39ed7<*const RpoNumber>,
        __Cr_tuple_ae173,
        __Cr___tree_07227<
            __value_type<RpoNumber, *mut T>,
            __map_value_compare<RpoNumber, pair<RpoNumber, *mut T>, __Cr_less_755af<RpoNumber>>,
            ZoneAllocator<pair<RpoNumber, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<RpoNumber, *mut T>, pair<RpoNumber, *mut T>>>,
        >,
    >::__Cr_call_RpoNumber_ref_piecewise_construct_t_ref_tuple_R_8056f(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const RpoNumber>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_17657<
    T: Copy,
    const N: i32,
>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type_Capture_ptr_ZoneList_i32_ptr,
        __map_value_compare<*mut Capture, pair_6a94, ParserImpl_CaptureNameLess<T, N>>,
        ZoneAllocator<pair_6a94>,
        __Cr_tuple_39ed7<*const *mut Capture>,
        __Cr_tuple_39ed7<*mut *mut ZoneList<i32>>,
        __Cr___tree_07227<
            __value_type_Capture_ptr_ZoneList_i32_ptr,
            __map_value_compare<*mut Capture, pair_6a94, ParserImpl_CaptureNameLess<T, N>>,
            ZoneAllocator<pair_6a94>,
            ZoneAllocator_2b9a,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type_Capture_ptr_ZoneList_i32_ptr,
        __map_value_compare<*mut Capture, pair_6a94, ParserImpl_CaptureNameLess<T, N>>,
        ZoneAllocator<pair_6a94>,
        __Cr_tuple_39ed7<*const *mut Capture>,
        __Cr_tuple_39ed7<*mut *mut ZoneList<i32>>,
        __Cr___tree_07227<
            __value_type_Capture_ptr_ZoneList_i32_ptr,
            __map_value_compare<*mut Capture, pair_6a94, ParserImpl_CaptureNameLess<T, N>>,
            ZoneAllocator<pair_6a94>,
            ZoneAllocator_2b9a,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const *mut Capture>,
    __tuple2: *mut __Cr_tuple_39ed7<*mut *mut ZoneList<i32>>,
) -> pair<__tree_iterator_42b5, bool> {
    __Cr___tree___emplace_unique_Lambda_1078_ba33b::<
        __value_type_Capture_ptr_ZoneList_i32_ptr,
        __map_value_compare<*mut Capture, pair_6a94, ParserImpl_CaptureNameLess<T, N>>,
        ZoneAllocator<pair_6a94>,
        __Cr_tuple_39ed7<*const *mut Capture>,
        __Cr_tuple_39ed7<*mut *mut ZoneList<i32>>,
        __Cr___tree_07227<
            __value_type_Capture_ptr_ZoneList_i32_ptr,
            __map_value_compare<*mut Capture, pair_6a94, ParserImpl_CaptureNameLess<T, N>>,
            ZoneAllocator<pair_6a94>,
            ZoneAllocator_2b9a,
        >,
    >::call_Capture_ptr_ref(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const *mut Capture>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_d0ec3<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        __map_value_compare<SourceId, pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>, __Cr_less_755af<SourceId>>,
        allocator<pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const SourceId>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                SourceId,
                pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<SourceId>,
            >,
            allocator<pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >,
    p3: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        __map_value_compare<SourceId, pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>, __Cr_less_755af<SourceId>>,
        allocator<pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const SourceId>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                SourceId,
                pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<SourceId>,
            >,
            allocator<pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const SourceId>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        *mut __Cr___tree_node_c55ed<
            __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                    pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___tree___emplace_unique_Lambda_1078_ba33b::<
        __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        __map_value_compare<SourceId, pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>, __Cr_less_755af<SourceId>>,
        allocator<pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const SourceId>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                SourceId,
                pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<SourceId>,
            >,
            allocator<pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >::__Cr_call_SourceId_ref_piecewise_construct_t_ref_tuple_So_fa1af(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const SourceId>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_e7f69<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __unordered_map_hasher<
            String16,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            hash_String16,
            __Cr_equal_to_7c429<String16>,
        >,
        __unordered_map_equal<
            String16,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_equal_to_7c429<String16>,
            hash_String16,
        >,
        allocator<pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        __Cr_tuple_39ed7<*const String16>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __unordered_map_hasher<
                String16,
                pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                hash_String16,
                __Cr_equal_to_7c429<String16>,
            >,
            __unordered_map_equal<
                String16,
                pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_equal_to_7c429<String16>,
                hash_String16,
            >,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __unordered_map_hasher<
            String16,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            hash_String16,
            __Cr_equal_to_7c429<String16>,
        >,
        __unordered_map_equal<
            String16,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_equal_to_7c429<String16>,
            hash_String16,
        >,
        allocator<pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        __Cr_tuple_39ed7<*const String16>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __unordered_map_hasher<
                String16,
                pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                hash_String16,
                __Cr_equal_to_7c429<String16>,
            >,
            __unordered_map_equal<
                String16,
                pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_equal_to_7c429<String16>,
                hash_String16,
            >,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const String16>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_2493f::<
        __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __unordered_map_hasher<
            String16,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            hash_String16,
            __Cr_equal_to_7c429<String16>,
        >,
        __unordered_map_equal<
            String16,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_equal_to_7c429<String16>,
            hash_String16,
        >,
        allocator<pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        __Cr_tuple_39ed7<*const String16>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __unordered_map_hasher<
                String16,
                pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                hash_String16,
                __Cr_equal_to_7c429<String16>,
            >,
            __unordered_map_equal<
                String16,
                pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_equal_to_7c429<String16>,
                hash_String16,
            >,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >::__Cr_call_String16_ref_piecewise_construct_t_ref_tuple_St_94a17(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const String16>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_0767d<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            String16,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            hash_String16,
            __Cr_equal_to_7c429<String16>,
        >,
        __unordered_map_equal<
            String16,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<String16>,
            hash_String16,
        >,
        allocator<pair<String16, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const String16>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                String16,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                hash_String16,
                __Cr_equal_to_7c429<String16>,
            >,
            __unordered_map_equal<
                String16,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<String16>,
                hash_String16,
            >,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            String16,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            hash_String16,
            __Cr_equal_to_7c429<String16>,
        >,
        __unordered_map_equal<
            String16,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<String16>,
            hash_String16,
        >,
        allocator<pair<String16, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const String16>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                String16,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                hash_String16,
                __Cr_equal_to_7c429<String16>,
            >,
            __unordered_map_equal<
                String16,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<String16>,
                hash_String16,
            >,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const String16>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                    pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_2493f::<
        __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            String16,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            hash_String16,
            __Cr_equal_to_7c429<String16>,
        >,
        __unordered_map_equal<
            String16,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<String16>,
            hash_String16,
        >,
        allocator<pair<String16, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const String16>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                String16,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                hash_String16,
                __Cr_equal_to_7c429<String16>,
            >,
            __unordered_map_equal<
                String16,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<String16>,
                hash_String16,
            >,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >::__Cr_call_String16_ref_piecewise_construct_t_ref_tuple_St_58c05(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const String16>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_1e41f<T: Copy>(
    p1: __priority_tag_1,
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<*mut T, i32>,
        __unordered_map_hasher<*mut T, pair<*mut T, i32>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, i32>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, i32>>,
        __Cr_tuple_39ed7<*const *mut T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, i32>,
            __unordered_map_hasher<*mut T, pair<*mut T, i32>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, i32>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, i32>,
        >,
    >,
    p3: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<*mut T, i32>,
        __unordered_map_hasher<*mut T, pair<*mut T, i32>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, i32>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, i32>>,
        __Cr_tuple_39ed7<*const *mut T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, i32>,
            __unordered_map_hasher<*mut T, pair<*mut T, i32>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, i32>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, i32>,
        >,
    >,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut __Cr_tuple_39ed7<*const *mut T>,
    __tuple2: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, i32>, pair<*mut T, i32>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*mut T, i32>, pair<*mut T, i32>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, i32>, pair<*mut T, i32>>>>,
        __hash_node<__hash_value_type<*mut T, i32>, pair<*mut T, i32>>,
    >: rt::Destroy,
{
    __Cr___hash_table___emplace_unique_Lambda_792_2493f::<
        __hash_value_type<*mut T, i32>,
        __unordered_map_hasher<*mut T, pair<*mut T, i32>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, i32>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, i32>>,
        __Cr_tuple_39ed7<*const *mut T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, i32>,
            __unordered_map_hasher<*mut T, pair<*mut T, i32>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, i32>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, i32>,
        >,
    >::__Cr_call_T_piecewise_construct_t_ref_T_tuple_ref_const_4f40d(
        &raw const __with_key,
        __Cr_get_T_1086_dd313::<*const *mut T>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_u16_ref<_Args0: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        u16,
        __Cr_less_755af<u16>,
        allocator<u16>,
        _Args0,
        __tree_u16_less_u16_allocator_u16,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        u16,
        __Cr_less_755af<u16>,
        allocator<u16>,
        _Args0,
        __tree_u16_less_u16_allocator_u16,
    >,
    __args: *mut u16,
) -> pair<__tree_iterator_u16_be7a, bool> {
    __try_key_extraction_impl_u16_ref::<_Args0>(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

#[cfg(feature = "unittests")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_797cd<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        *const T,
        __Cr_hash_1c9ed<*const T>,
        __Cr_equal_to_7c429<*const T>,
        allocator<*const T>,
        *const T,
        __Cr___hash_table_761e3<*const T, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>, *const T>,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        *const T,
        __Cr_hash_1c9ed<*const T>,
        __Cr_equal_to_7c429<*const T>,
        allocator<*const T>,
        *const T,
        __Cr___hash_table_761e3<*const T, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>, *const T>,
    >,
    __args: *mut *const T,
) -> pair<__hash_iterator<*mut __hash_node<*const T, *const T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<*const T, *const T>,
        __hash_node_destructor<allocator<__hash_node<*const T, *const T>>>,
        __hash_node<*const T, *const T>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_97ee5::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_c0b5d<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        *const T,
        __Cr_hash_1c9ed<*const T>,
        __Cr_equal_to_7c429<*const T>,
        allocator<*const T>,
        *const *const T,
        __Cr___hash_table_761e3<*const T, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>, *const T>,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        *const T,
        __Cr_hash_1c9ed<*const T>,
        __Cr_equal_to_7c429<*const T>,
        allocator<*const T>,
        *const *const T,
        __Cr___hash_table_761e3<*const T, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>, *const T>,
    >,
    __args: *const *const T,
) -> pair<__hash_iterator<*mut __hash_node<*const T, *const T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<*const T, *const T>,
        __hash_node_destructor<allocator<__hash_node<*const T, *const T>>>,
        __hash_node<*const T, *const T>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_4ec43::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "unittests")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_a4c79<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        *const T,
        __Cr_less_755af<*const T>,
        allocator<*const T>,
        *const *const T,
        __Cr___tree_16ad7<*const T, __Cr_less_755af<*const T>, allocator<*const T>>,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        *const T,
        __Cr_less_755af<*const T>,
        allocator<*const T>,
        *const *const T,
        __Cr___tree_16ad7<*const T, __Cr_less_755af<*const T>, allocator<*const T>>,
    >,
    __args: *const *const T,
) -> pair<__tree_iterator<*const T, *mut __Cr___tree_node_c55ed<*const T, *const T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<*const T, *const T>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<*const T, *const T>>>,
        __Cr___tree_node_c55ed<*const T, *const T>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_4009f::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_67e7b<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        __hash_value_type<*const Block, T>,
        __unordered_map_hasher<
            *const Block,
            pair<*const Block, T>,
            crate::src::base::hashing::hash<*const Block>,
            __Cr_equal_to_7c429<*const Block>,
        >,
        __unordered_map_equal<
            *const Block,
            pair<*const Block, T>,
            __Cr_equal_to_7c429<*const Block>,
            crate::src::base::hashing::hash<*const Block>,
        >,
        ZoneAllocator<pair<*const Block, T>>,
        pair<*const Block, T>,
        __Cr___hash_table_51e7d<
            __hash_value_type<*const Block, T>,
            __unordered_map_hasher<
                *const Block,
                pair<*const Block, T>,
                crate::src::base::hashing::hash<*const Block>,
                __Cr_equal_to_7c429<*const Block>,
            >,
            __unordered_map_equal<
                *const Block,
                pair<*const Block, T>,
                __Cr_equal_to_7c429<*const Block>,
                crate::src::base::hashing::hash<*const Block>,
            >,
            pair<*const Block, T>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        __hash_value_type<*const Block, T>,
        __unordered_map_hasher<
            *const Block,
            pair<*const Block, T>,
            crate::src::base::hashing::hash<*const Block>,
            __Cr_equal_to_7c429<*const Block>,
        >,
        __unordered_map_equal<
            *const Block,
            pair<*const Block, T>,
            __Cr_equal_to_7c429<*const Block>,
            crate::src::base::hashing::hash<*const Block>,
        >,
        ZoneAllocator<pair<*const Block, T>>,
        pair<*const Block, T>,
        __Cr___hash_table_51e7d<
            __hash_value_type<*const Block, T>,
            __unordered_map_hasher<
                *const Block,
                pair<*const Block, T>,
                crate::src::base::hashing::hash<*const Block>,
                __Cr_equal_to_7c429<*const Block>,
            >,
            __unordered_map_equal<
                *const Block,
                pair<*const Block, T>,
                __Cr_equal_to_7c429<*const Block>,
                crate::src::base::hashing::hash<*const Block>,
            >,
            pair<*const Block, T>,
        >,
    >,
    __args: *mut pair<*const Block, T>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>,
        __hash_node_destructor<ZoneAllocator<__hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>>>,
        __hash_node<__hash_value_type<*const Block, T>, pair<*const Block, T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_bab0b::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_T_tuple_bfbbf<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<*const T, OpIndex>,
        __unordered_map_hasher<
            *const T,
            pair<*const T, OpIndex>,
            crate::src::base::hashing::hash<*const T>,
            __Cr_equal_to_7c429<*const T>,
        >,
        __unordered_map_equal<
            *const T,
            pair<*const T, OpIndex>,
            __Cr_equal_to_7c429<*const T>,
            crate::src::base::hashing::hash<*const T>,
        >,
        ZoneAllocator<pair<*const T, OpIndex>>,
        __Cr_tuple_39ed7<*const *const T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_51e7d<
            __hash_value_type<*const T, OpIndex>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, OpIndex>,
                crate::src::base::hashing::hash<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, OpIndex>,
                __Cr_equal_to_7c429<*const T>,
                crate::src::base::hashing::hash<*const T>,
            >,
            pair<*const T, OpIndex>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<*const T, OpIndex>,
        __unordered_map_hasher<
            *const T,
            pair<*const T, OpIndex>,
            crate::src::base::hashing::hash<*const T>,
            __Cr_equal_to_7c429<*const T>,
        >,
        __unordered_map_equal<
            *const T,
            pair<*const T, OpIndex>,
            __Cr_equal_to_7c429<*const T>,
            crate::src::base::hashing::hash<*const T>,
        >,
        ZoneAllocator<pair<*const T, OpIndex>>,
        __Cr_tuple_39ed7<*const *const T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_51e7d<
            __hash_value_type<*const T, OpIndex>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, OpIndex>,
                crate::src::base::hashing::hash<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, OpIndex>,
                __Cr_equal_to_7c429<*const T>,
                crate::src::base::hashing::hash<*const T>,
            >,
            pair<*const T, OpIndex>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const *const T>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>>,
        __hash_node_destructor<
            ZoneAllocator<__hash_node<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>>>,
        >,
        __hash_node<__hash_value_type<*const T, OpIndex>, pair<*const T, OpIndex>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_fcf15::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_T_tuple_a18ad<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<*const T, *const BasicBlock>,
        __unordered_map_hasher<
            *const T,
            pair<*const T, *const BasicBlock>,
            __Cr_hash_1c9ed<*const T>,
            __Cr_equal_to_7c429<*const T>,
        >,
        __unordered_map_equal<
            *const T,
            pair<*const T, *const BasicBlock>,
            __Cr_equal_to_7c429<*const T>,
            __Cr_hash_1c9ed<*const T>,
        >,
        allocator<pair<*const T, *const BasicBlock>>,
        __Cr_tuple_39ed7<*const *const T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*const T, *const BasicBlock>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, *const BasicBlock>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, *const BasicBlock>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, *const BasicBlock>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<*const T, *const BasicBlock>,
        __unordered_map_hasher<
            *const T,
            pair<*const T, *const BasicBlock>,
            __Cr_hash_1c9ed<*const T>,
            __Cr_equal_to_7c429<*const T>,
        >,
        __unordered_map_equal<
            *const T,
            pair<*const T, *const BasicBlock>,
            __Cr_equal_to_7c429<*const T>,
            __Cr_hash_1c9ed<*const T>,
        >,
        allocator<pair<*const T, *const BasicBlock>>,
        __Cr_tuple_39ed7<*const *const T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*const T, *const BasicBlock>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, *const BasicBlock>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, *const BasicBlock>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, *const BasicBlock>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const *const T>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<
    __hash_iterator<
        *mut __hash_node<__hash_value_type<*const T, *const BasicBlock>, pair<*const T, *const BasicBlock>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*const T, *const BasicBlock>, pair<*const T, *const BasicBlock>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<*const T, *const BasicBlock>, pair<*const T, *const BasicBlock>>>,
        >,
        __hash_node<__hash_value_type<*const T, *const BasicBlock>, pair<*const T, *const BasicBlock>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_2997b::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_B<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            *const BasicBlock,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_hash_1c9ed<*const BasicBlock>,
            __Cr_equal_to_7c429<*const BasicBlock>,
        >,
        __unordered_map_equal<
            *const BasicBlock,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<*const BasicBlock>,
            __Cr_hash_1c9ed<*const BasicBlock>,
        >,
        allocator<pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const *const BasicBlock>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                *const BasicBlock,
                pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_1c9ed<*const BasicBlock>,
                __Cr_equal_to_7c429<*const BasicBlock>,
            >,
            __unordered_map_equal<
                *const BasicBlock,
                pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<*const BasicBlock>,
                __Cr_hash_1c9ed<*const BasicBlock>,
            >,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            *const BasicBlock,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_hash_1c9ed<*const BasicBlock>,
            __Cr_equal_to_7c429<*const BasicBlock>,
        >,
        __unordered_map_equal<
            *const BasicBlock,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<*const BasicBlock>,
            __Cr_hash_1c9ed<*const BasicBlock>,
        >,
        allocator<pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const *const BasicBlock>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                *const BasicBlock,
                pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_1c9ed<*const BasicBlock>,
                __Cr_equal_to_7c429<*const BasicBlock>,
            >,
            __unordered_map_equal<
                *const BasicBlock,
                pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<*const BasicBlock>,
                __Cr_hash_1c9ed<*const BasicBlock>,
            >,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const *const BasicBlock>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                    pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<*const BasicBlock, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_de7cf::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_T_tuple_e3b05<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<*const T, i32>,
        __unordered_map_hasher<*const T, pair<*const T, i32>, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>>,
        __unordered_map_equal<*const T, pair<*const T, i32>, __Cr_equal_to_7c429<*const T>, __Cr_hash_1c9ed<*const T>>,
        allocator<pair<*const T, i32>>,
        __Cr_tuple_39ed7<*const *const T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*const T, i32>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, i32>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, i32>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, i32>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<*const T, i32>,
        __unordered_map_hasher<*const T, pair<*const T, i32>, __Cr_hash_1c9ed<*const T>, __Cr_equal_to_7c429<*const T>>,
        __unordered_map_equal<*const T, pair<*const T, i32>, __Cr_equal_to_7c429<*const T>, __Cr_hash_1c9ed<*const T>>,
        allocator<pair<*const T, i32>>,
        __Cr_tuple_39ed7<*const *const T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*const T, i32>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, i32>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, i32>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, i32>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const *const T>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, i32>, pair<*const T, i32>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*const T, i32>, pair<*const T, i32>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*const T, i32>, pair<*const T, i32>>>>,
        __hash_node<__hash_value_type<*const T, i32>, pair<*const T, i32>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_881c9::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_a81d9<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        __hash_value_type<*const T, usize>,
        __unordered_map_hasher<
            *const T,
            pair<*const T, usize>,
            __Cr_hash_1c9ed<*const T>,
            __Cr_equal_to_7c429<*const T>,
        >,
        __unordered_map_equal<
            *const T,
            pair<*const T, usize>,
            __Cr_equal_to_7c429<*const T>,
            __Cr_hash_1c9ed<*const T>,
        >,
        allocator<pair<*const T, usize>>,
        pair<*const T, usize>,
        __Cr___hash_table_761e3<
            __hash_value_type<*const T, usize>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, usize>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, usize>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, usize>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        __hash_value_type<*const T, usize>,
        __unordered_map_hasher<
            *const T,
            pair<*const T, usize>,
            __Cr_hash_1c9ed<*const T>,
            __Cr_equal_to_7c429<*const T>,
        >,
        __unordered_map_equal<
            *const T,
            pair<*const T, usize>,
            __Cr_equal_to_7c429<*const T>,
            __Cr_hash_1c9ed<*const T>,
        >,
        allocator<pair<*const T, usize>>,
        pair<*const T, usize>,
        __Cr___hash_table_761e3<
            __hash_value_type<*const T, usize>,
            __unordered_map_hasher<
                *const T,
                pair<*const T, usize>,
                __Cr_hash_1c9ed<*const T>,
                __Cr_equal_to_7c429<*const T>,
            >,
            __unordered_map_equal<
                *const T,
                pair<*const T, usize>,
                __Cr_equal_to_7c429<*const T>,
                __Cr_hash_1c9ed<*const T>,
            >,
            pair<*const T, usize>,
        >,
    >,
    __args: *mut pair<*const T, usize>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>>>,
        __hash_node<__hash_value_type<*const T, usize>, pair<*const T, usize>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_d129b::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_ceb29<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        *mut T,
        __Cr_less_755af<*mut T>,
        allocator<*mut T>,
        *const *mut T,
        __Cr___tree_16ad7<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        *mut T,
        __Cr_less_755af<*mut T>,
        allocator<*mut T>,
        *const *mut T,
        __Cr___tree_16ad7<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>,
    >,
    __args: *const *mut T,
) -> pair<__tree_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<*mut T, *mut T>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<*mut T, *mut T>>>,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_92971::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_54c29<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        *mut T,
        __Cr_less_755af<*mut T>,
        allocator<*mut T>,
        *mut T,
        __Cr___tree_16ad7<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        *mut T,
        __Cr_less_755af<*mut T>,
        allocator<*mut T>,
        *mut T,
        __Cr___tree_16ad7<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>,
    >,
    __args: *mut *mut T,
) -> pair<__tree_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<*mut T, *mut T>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<*mut T, *mut T>>>,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_97d0d::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_T_106_2665b<T: Copy, U: Copy, V: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_hash_1c9ed<*mut T>,
            __Cr_equal_to_7c429<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_equal_to_7c429<*mut T>,
            __Cr_hash_1c9ed<*mut T>,
        >,
        allocator<pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>>,
        *mut V,
        __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_hash_1c9ed<*mut T>,
                __Cr_equal_to_7c429<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_equal_to_7c429<*mut T>,
                __Cr_hash_1c9ed<*mut T>,
            >,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_hash_1c9ed<*mut T>,
            __Cr_equal_to_7c429<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_equal_to_7c429<*mut T>,
            __Cr_hash_1c9ed<*mut T>,
        >,
        allocator<pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>>,
        *mut V,
        __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_hash_1c9ed<*mut T>,
                __Cr_equal_to_7c429<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_equal_to_7c429<*mut T>,
                __Cr_hash_1c9ed<*mut T>,
            >,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    __args: *mut *mut T,
    __args_4: *mut __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                    pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_T_68_208a1::<T, U, V>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_7c023<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        *mut T,
        __Cr_hash_1c9ed<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
        allocator<*mut T>,
        *const *mut T,
        __Cr___hash_table_761e3<*mut T, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        *mut T,
        __Cr_hash_1c9ed<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
        allocator<*mut T>,
        *const *mut T,
        __Cr___hash_table_761e3<*mut T, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>,
    >,
    __args: *const *mut T,
) -> pair<__hash_iterator<*mut __hash_node<*mut T, *mut T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<*mut T, *mut T>,
        __hash_node_destructor<allocator<__hash_node<*mut T, *mut T>>>,
        __hash_node<*mut T, *mut T>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_75b2d::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_i_0b5dd<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<i32, shared_ptr<T, *mut T>>,
        __unordered_map_hasher<i32, pair<i32, shared_ptr<T, *mut T>>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
        __unordered_map_equal<i32, pair<i32, shared_ptr<T, *mut T>>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
        allocator<pair<i32, shared_ptr<T, *mut T>>>,
        __Cr_tuple_39ed7<*const i32>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, shared_ptr<T, *mut T>>,
            __unordered_map_hasher<
                i32,
                pair<i32, shared_ptr<T, *mut T>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, shared_ptr<T, *mut T>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, shared_ptr<T, *mut T>>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<i32, shared_ptr<T, *mut T>>,
        __unordered_map_hasher<i32, pair<i32, shared_ptr<T, *mut T>>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
        __unordered_map_equal<i32, pair<i32, shared_ptr<T, *mut T>>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
        allocator<pair<i32, shared_ptr<T, *mut T>>>,
        __Cr_tuple_39ed7<*const i32>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, shared_ptr<T, *mut T>>,
            __unordered_map_hasher<
                i32,
                pair<i32, shared_ptr<T, *mut T>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, shared_ptr<T, *mut T>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, shared_ptr<T, *mut T>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const i32>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<
    __hash_iterator<*mut __hash_node<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>>>,
        >,
        __hash_node<__hash_value_type<i32, shared_ptr<T, *mut T>>, pair<i32, shared_ptr<T, *mut T>>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_f4519::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_i_c1229<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<i32, Handle<T>>,
        __unordered_map_hasher<i32, pair<i32, Handle<T>>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
        __unordered_map_equal<i32, pair<i32, Handle<T>>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
        allocator<pair<i32, Handle<T>>>,
        __Cr_tuple_39ed7<*mut i32>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, Handle<T>>,
            __unordered_map_hasher<i32, pair<i32, Handle<T>>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            __unordered_map_equal<i32, pair<i32, Handle<T>>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
            pair<i32, Handle<T>>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<i32, Handle<T>>,
        __unordered_map_hasher<i32, pair<i32, Handle<T>>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
        __unordered_map_equal<i32, pair<i32, Handle<T>>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
        allocator<pair<i32, Handle<T>>>,
        __Cr_tuple_39ed7<*mut i32>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, Handle<T>>,
            __unordered_map_hasher<i32, pair<i32, Handle<T>>, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            __unordered_map_equal<i32, pair<i32, Handle<T>>, __Cr_equal_to_7c429<i32>, __Cr_hash_27b25<i32>>,
            pair<i32, Handle<T>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut i32>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>>>,
        __hash_node<__hash_value_type<i32, Handle<T>>, pair<i32, Handle<T>>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_c0575::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_i32_ref_T_106_ec0e1<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            i32,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_hash_27b25<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            i32,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<i32>,
            __Cr_hash_27b25<i32>,
        >,
        allocator<pair<i32, __Cr_vector_a38e9<T, allocator<T>>>>,
        *mut i32,
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            i32,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_hash_27b25<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            i32,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<i32>,
            __Cr_hash_27b25<i32>,
        >,
        allocator<pair<i32, __Cr_vector_a38e9<T, allocator<T>>>>,
        *mut i32,
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __args: *mut i32,
    __args_4: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                    pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<i32, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<i32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_i32_ref_T_68_b7067::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_Lambda_Lambda_i32_ref_106<_Args0: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        i32,
        __Cr_hash_27b25<i32>,
        __Cr_equal_to_7c429<i32>,
        allocator<i32>,
        _Args0,
        __hash_table_i32_hash_i32_f592,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        i32,
        __Cr_hash_27b25<i32>,
        __Cr_equal_to_7c429<i32>,
        allocator<i32>,
        _Args0,
        __hash_table_i32_hash_i32_f592,
    >,
    __args: *mut i32,
) -> pair<__hash_iterator___hash_node_i32_void_ptr_ptr, bool> {
    __try_key_extraction_impl___priority_tag_1_Lambda_Lambda_i32_ref_43::<_Args0>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_4f835<T: Copy, U: Copy, V: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        __hash_value_type<i32, SnapshotTableKey<T, U, V>>,
        __unordered_map_hasher<
            i32,
            pair<i32, SnapshotTableKey<T, U, V>>,
            crate::src::base::hashing::hash<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            i32,
            pair<i32, SnapshotTableKey<T, U, V>>,
            __Cr_equal_to_7c429<i32>,
            crate::src::base::hashing::hash<i32>,
        >,
        ZoneAllocator<pair<i32, SnapshotTableKey<T, U, V>>>,
        pair<i32, SnapshotTableKey<T, U, V>>,
        __Cr___hash_table_51e7d<
            __hash_value_type<i32, SnapshotTableKey<T, U, V>>,
            __unordered_map_hasher<
                i32,
                pair<i32, SnapshotTableKey<T, U, V>>,
                crate::src::base::hashing::hash<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, SnapshotTableKey<T, U, V>>,
                __Cr_equal_to_7c429<i32>,
                crate::src::base::hashing::hash<i32>,
            >,
            pair<i32, SnapshotTableKey<T, U, V>>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        __hash_value_type<i32, SnapshotTableKey<T, U, V>>,
        __unordered_map_hasher<
            i32,
            pair<i32, SnapshotTableKey<T, U, V>>,
            crate::src::base::hashing::hash<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            i32,
            pair<i32, SnapshotTableKey<T, U, V>>,
            __Cr_equal_to_7c429<i32>,
            crate::src::base::hashing::hash<i32>,
        >,
        ZoneAllocator<pair<i32, SnapshotTableKey<T, U, V>>>,
        pair<i32, SnapshotTableKey<T, U, V>>,
        __Cr___hash_table_51e7d<
            __hash_value_type<i32, SnapshotTableKey<T, U, V>>,
            __unordered_map_hasher<
                i32,
                pair<i32, SnapshotTableKey<T, U, V>>,
                crate::src::base::hashing::hash<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, SnapshotTableKey<T, U, V>>,
                __Cr_equal_to_7c429<i32>,
                crate::src::base::hashing::hash<i32>,
            >,
            pair<i32, SnapshotTableKey<T, U, V>>,
        >,
    >,
    __args: *mut pair<i32, SnapshotTableKey<T, U, V>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<__hash_value_type<i32, SnapshotTableKey<T, U, V>>, pair<i32, SnapshotTableKey<T, U, V>>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<i32, SnapshotTableKey<T, U, V>>, pair<i32, SnapshotTableKey<T, U, V>>>,
        __hash_node_destructor<
            ZoneAllocator<
                __hash_node<__hash_value_type<i32, SnapshotTableKey<T, U, V>>, pair<i32, SnapshotTableKey<T, U, V>>>,
            >,
        >,
        __hash_node<__hash_value_type<i32, SnapshotTableKey<T, U, V>>, pair<i32, SnapshotTableKey<T, U, V>>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_e8f21::<T, U, V>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_12d41<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __unordered_map_hasher<
            i32,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_hash_27b25<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            i32,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_equal_to_7c429<i32>,
            __Cr_hash_27b25<i32>,
        >,
        allocator<pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __unordered_map_hasher<
            i32,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_hash_27b25<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            i32,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_equal_to_7c429<i32>,
            __Cr_hash_27b25<i32>,
        >,
        allocator<pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __Cr___hash_table_761e3<
            __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __unordered_map_hasher<
                i32,
                pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                i32,
                pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    __args: *mut pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<i32, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_638c7::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "unittests")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_i32_ref_T_106_ea443<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, T>>,
        *const i32,
        *const T,
        __Cr___tree_07227<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, T>>,
        *const i32,
        *const T,
        __Cr___tree_07227<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>,
        >,
    >,
    __args: *const i32,
    __args_4: *const T,
) -> pair<__tree_iterator<__value_type<i32, T>, *mut __Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>>,
        __Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_i32_ref_T_68_2005f::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_i_9e1e1<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, *mut T>>,
        __Cr_tuple_39ed7<*const i32>,
        __Cr_tuple_ae173,
        __Cr___tree_07227<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, *mut T>>,
        __Cr_tuple_39ed7<*const i32>,
        __Cr_tuple_ae173,
        __Cr___tree_07227<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const i32>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<i32, *mut T>,
        *mut __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>>,
        __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_cdc4b::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_i_476cb<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        allocator<pair<i32, *mut T>>,
        __Cr_tuple_39ed7<*const i32>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            allocator<pair<i32, *mut T>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        allocator<pair<i32, *mut T>>,
        __Cr_tuple_39ed7<*const i32>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            allocator<pair<i32, *mut T>>,
        >,
    >,
    __args: piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const i32>,
    __args_5: __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<i32, *mut T>,
        *mut __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>>,
        __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_0402f::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_i32_ref_T_106_3aa45<T: Copy, _Args0: Copy, _Args1: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, T>>,
        _Args0,
        _Args1,
        __Cr___tree_07227<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<i32, T>,
        __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, T>>,
        _Args0,
        _Args1,
        __Cr___tree_07227<
            __value_type<i32, T>,
            __map_value_compare<i32, pair<i32, T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, T>>,
            ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>,
        >,
    >,
    __args: *mut i32,
    __args_4: *mut T,
) -> pair<__tree_iterator<__value_type<i32, T>, *mut __Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>>>,
        __Cr___tree_node_51565<__value_type<i32, T>, pair<i32, T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_i32_ref_T_68_3d719::<T, _Args0, _Args1>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_i32_ref_T_106_14d6d<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, *mut T>>,
        *mut i32,
        *mut *mut T,
        __Cr___tree_07227<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        ZoneAllocator<pair<i32, *mut T>>,
        *mut i32,
        *mut *mut T,
        __Cr___tree_07227<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            ZoneAllocator<pair<i32, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>,
        >,
    >,
    __args: *mut i32,
    __args_4: *mut *mut T,
) -> pair<
    __tree_iterator<
        __value_type<i32, *mut T>,
        *mut __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>>,
        __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_i32_ref_T_68_5fadf::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_9ce51<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        allocator<pair<i32, *mut T>>,
        pair<i32, *mut T>,
        __Cr___tree_16ad7<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            allocator<pair<i32, *mut T>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<i32, *mut T>,
        __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
        allocator<pair<i32, *mut T>>,
        pair<i32, *mut T>,
        __Cr___tree_16ad7<
            __value_type<i32, *mut T>,
            __map_value_compare<i32, pair<i32, *mut T>, __Cr_less_755af<i32>>,
            allocator<pair<i32, *mut T>>,
        >,
    >,
    __args: *mut pair<i32, *mut T>,
) -> pair<
    __tree_iterator<
        __value_type<i32, *mut T>,
        *mut __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>>>,
        __Cr___tree_node_c55ed<__value_type<i32, *mut T>, pair<i32, *mut T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_321db::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "shell")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_21a5b<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<pair<string, i32>, Global<T>>,
        __map_value_compare<pair<string, i32>, pair<pair<string, i32>, Global<T>>, less_pair_string_ModuleType>,
        allocator<pair<pair<string, i32>, Global<T>>>,
        pair<pair<string, i32>, Global<T>>,
        __Cr___tree_16ad7<
            __value_type<pair<string, i32>, Global<T>>,
            __map_value_compare<pair<string, i32>, pair<pair<string, i32>, Global<T>>, less_pair_string_ModuleType>,
            allocator<pair<pair<string, i32>, Global<T>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<pair<string, i32>, Global<T>>,
        __map_value_compare<pair<string, i32>, pair<pair<string, i32>, Global<T>>, less_pair_string_ModuleType>,
        allocator<pair<pair<string, i32>, Global<T>>>,
        pair<pair<string, i32>, Global<T>>,
        __Cr___tree_16ad7<
            __value_type<pair<string, i32>, Global<T>>,
            __map_value_compare<pair<string, i32>, pair<pair<string, i32>, Global<T>>, less_pair_string_ModuleType>,
            allocator<pair<pair<string, i32>, Global<T>>>,
        >,
    >,
    __args: *mut pair<pair<string, i32>, Global<T>>,
) -> pair<
    __tree_iterator<
        __value_type<pair<string, i32>, Global<T>>,
        *mut __Cr___tree_node_c55ed<__value_type<pair<string, i32>, Global<T>>, pair<pair<string, i32>, Global<T>>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<pair<string, i32>, Global<T>>, pair<pair<string, i32>, Global<T>>>,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<__value_type<pair<string, i32>, Global<T>>, pair<pair<string, i32>, Global<T>>>,
            >,
        >,
        __Cr___tree_node_c55ed<__value_type<pair<string, i32>, Global<T>>, pair<pair<string, i32>, Global<T>>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_ef247::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_pair_Node_ptr_usize_ref_T_106_d089f<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<pair<*mut Node, usize>, T>,
        __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
        ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
        *const pair<*mut Node, usize>,
        *const T,
        __Cr___tree_07227<
            __value_type<pair<*mut Node, usize>, T>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
            ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
            >,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<pair<*mut Node, usize>, T>,
        __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
        ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
        *const pair<*mut Node, usize>,
        *const T,
        __Cr___tree_07227<
            __value_type<pair<*mut Node, usize>, T>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
            ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
            >,
        >,
    >,
    __args: *const pair<*mut Node, usize>,
    __args_4: *const T,
) -> pair<
    __tree_iterator<
        __value_type<pair<*mut Node, usize>, T>,
        *mut __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
        __tree_node_destructor<
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
            >,
        >,
        __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_pair_Node_ptr_us_a08a9::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_pair_Node_ptr_usize_ref_T_106_591b1<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<pair<*mut Node, usize>, T>,
        __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
        ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
        *mut pair<*mut Node, usize>,
        *mut T,
        __Cr___tree_07227<
            __value_type<pair<*mut Node, usize>, T>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
            ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
            >,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<pair<*mut Node, usize>, T>,
        __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
        ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
        *mut pair<*mut Node, usize>,
        *mut T,
        __Cr___tree_07227<
            __value_type<pair<*mut Node, usize>, T>,
            __map_value_compare<pair<*mut Node, usize>, pair<pair<*mut Node, usize>, T>, less_pair_Node_ptr_usize>,
            ZoneAllocator<pair<pair<*mut Node, usize>, T>>,
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
            >,
        >,
    >,
    __args: *mut pair<*mut Node, usize>,
    __args_4: *mut T,
) -> pair<
    __tree_iterator<
        __value_type<pair<*mut Node, usize>, T>,
        *mut __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
        __tree_node_destructor<
            ZoneAllocator<
                __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
            >,
        >,
        __Cr___tree_node_c55ed<__value_type<pair<*mut Node, usize>, T>, pair<pair<*mut Node, usize>, T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_pair_Node_ptr_us_c5b8f::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_52ea5<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        shared_ptr<T, *mut T>,
        hash<shared_ptr<T, *mut T>>,
        __Cr_equal_to_7c429<shared_ptr<T, *mut T>>,
        allocator<shared_ptr<T, *mut T>>,
        *const shared_ptr<T, *mut T>,
        __Cr___hash_table_761e3<
            shared_ptr<T, *mut T>,
            hash<shared_ptr<T, *mut T>>,
            __Cr_equal_to_7c429<shared_ptr<T, *mut T>>,
            shared_ptr<T, *mut T>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        shared_ptr<T, *mut T>,
        hash<shared_ptr<T, *mut T>>,
        __Cr_equal_to_7c429<shared_ptr<T, *mut T>>,
        allocator<shared_ptr<T, *mut T>>,
        *const shared_ptr<T, *mut T>,
        __Cr___hash_table_761e3<
            shared_ptr<T, *mut T>,
            hash<shared_ptr<T, *mut T>>,
            __Cr_equal_to_7c429<shared_ptr<T, *mut T>>,
            shared_ptr<T, *mut T>,
        >,
    >,
    __args: *const shared_ptr<T, *mut T>,
) -> pair<__hash_iterator<*mut __hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
        __hash_node_destructor<allocator<__hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>>>,
        __hash_node<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_6644d::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_8d80b<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        shared_ptr<T, *mut T>,
        __Cr_less_755af<shared_ptr<T, *mut T>>,
        allocator<shared_ptr<T, *mut T>>,
        shared_ptr<T, *mut T>,
        __Cr___tree_16ad7<
            shared_ptr<T, *mut T>,
            __Cr_less_755af<shared_ptr<T, *mut T>>,
            allocator<shared_ptr<T, *mut T>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        shared_ptr<T, *mut T>,
        __Cr_less_755af<shared_ptr<T, *mut T>>,
        allocator<shared_ptr<T, *mut T>>,
        shared_ptr<T, *mut T>,
        __Cr___tree_16ad7<
            shared_ptr<T, *mut T>,
            __Cr_less_755af<shared_ptr<T, *mut T>>,
            allocator<shared_ptr<T, *mut T>>,
        >,
    >,
    __args: *mut shared_ptr<T, *mut T>,
) -> pair<
    __tree_iterator<shared_ptr<T, *mut T>, *mut __Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>>>,
        __Cr___tree_node_c55ed<shared_ptr<T, *mut T>, shared_ptr<T, *mut T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_bcab9::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_s_4e47d<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
        __unordered_map_hasher<
            string,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
            hash_string,
            __Cr_equal_to_7c429<string>,
        >,
        __unordered_map_equal<
            string,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
            __Cr_equal_to_7c429<string>,
            hash_string,
        >,
        allocator<pair<string, __Cr_optional_15d95<*mut Binding<T>>>>,
        __Cr_tuple_39ed7<*const string>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
            __unordered_map_hasher<
                string,
                pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
                hash_string,
                __Cr_equal_to_7c429<string>,
            >,
            __unordered_map_equal<
                string,
                pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
                __Cr_equal_to_7c429<string>,
                hash_string,
            >,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
        __unordered_map_hasher<
            string,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
            hash_string,
            __Cr_equal_to_7c429<string>,
        >,
        __unordered_map_equal<
            string,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
            __Cr_equal_to_7c429<string>,
            hash_string,
        >,
        allocator<pair<string, __Cr_optional_15d95<*mut Binding<T>>>>,
        __Cr_tuple_39ed7<*const string>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
            __unordered_map_hasher<
                string,
                pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
                hash_string,
                __Cr_equal_to_7c429<string>,
            >,
            __unordered_map_equal<
                string,
                pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
                __Cr_equal_to_7c429<string>,
                hash_string,
            >,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const string>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
                    pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<string, __Cr_optional_15d95<*mut Binding<T>>>,
            pair<string, __Cr_optional_15d95<*mut Binding<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_2146d::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_s_2ca77(
    __with_key: __hash_table_c338___emplace_unique_0c33_Lambda_792,
    __without_key: __hash_table_c338___emplace_unique_0c33_Lambda_841,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const string>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair_ea30 {
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_444eb(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_s_7231d<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<string, *const T>,
        __map_value_compare<string, pair<string, *const T>, __Cr_less_755af<string>>,
        allocator<pair<string, *const T>>,
        __Cr_tuple_39ed7<*const string>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<string, *const T>,
            __map_value_compare<string, pair<string, *const T>, __Cr_less_755af<string>>,
            allocator<pair<string, *const T>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<string, *const T>,
        __map_value_compare<string, pair<string, *const T>, __Cr_less_755af<string>>,
        allocator<pair<string, *const T>>,
        __Cr_tuple_39ed7<*const string>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<string, *const T>,
            __map_value_compare<string, pair<string, *const T>, __Cr_less_755af<string>>,
            allocator<pair<string, *const T>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const string>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<string, *const T>,
        *mut __Cr___tree_node_c55ed<__value_type<string, *const T>, pair<string, *const T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<string, *const T>, pair<string, *const T>>,
        __tree_node_destructor<
            allocator<__Cr___tree_node_c55ed<__value_type<string, *const T>, pair<string, *const T>>>,
        >,
        __Cr___tree_node_c55ed<__value_type<string, *const T>, pair<string, *const T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_d6b89::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_s_6d9f7<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __map_value_compare<
            string,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_less_755af<string>,
        >,
        allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        __Cr_tuple_39ed7<*const string>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __map_value_compare<
                string,
                pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_less_755af<string>,
            >,
            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __map_value_compare<
            string,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_less_755af<string>,
        >,
        allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        __Cr_tuple_39ed7<*const string>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __map_value_compare<
                string,
                pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_less_755af<string>,
            >,
            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const string>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        *mut __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_a8387::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_string_Lambda_deda(
    __with_key: __tree_ae29___emplace_unique_c497_Lambda_1078,
    __without_key: __tree_ae29___emplace_unique_c497_Lambda_1090,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut string>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__tree_iterator_f3e2, bool> {
    __try_key_extraction_impl_string_a597(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "unittests")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_s_13c93<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __map_value_compare<
            string,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_less_755af<string>,
        >,
        allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        __Cr_tuple_39ed7<*mut string>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __map_value_compare<
                string,
                pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_less_755af<string>,
            >,
            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __map_value_compare<
            string,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_less_755af<string>,
        >,
        allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        __Cr_tuple_39ed7<*mut string>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __map_value_compare<
                string,
                pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_less_755af<string>,
            >,
            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*mut string>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        *mut __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_daba1::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_string_ref_T_106_cc1bd<T: Copy, _Args1: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
        allocator<pair<string, T>>,
        *const string,
        _Args1,
        __Cr___tree_16ad7<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
            allocator<pair<string, T>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
        allocator<pair<string, T>>,
        *const string,
        _Args1,
        __Cr___tree_16ad7<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
            allocator<pair<string, T>>,
        >,
    >,
    __args: *const string,
    __args_4: *mut T,
) -> pair<
    __tree_iterator<__value_type<string, T>, *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>>,
        __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_string_ref_T_68_a5921::<T, _Args1>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_7155d<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __map_value_compare<
            string,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_less_755af<string>,
        >,
        allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __Cr___tree_16ad7<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __map_value_compare<
                string,
                pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_less_755af<string>,
            >,
            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __map_value_compare<
            string,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_less_755af<string>,
        >,
        allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __Cr___tree_16ad7<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __map_value_compare<
                string,
                pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_less_755af<string>,
            >,
            allocator<pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        >,
    >,
    __args: *mut pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
) -> pair<
    __tree_iterator<
        __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        *mut __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<string, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_a7961::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_68293<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
        allocator<pair<string, T>>,
        pair<string, T>,
        __Cr___tree_16ad7<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
            allocator<pair<string, T>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
        allocator<pair<string, T>>,
        pair<string, T>,
        __Cr___tree_16ad7<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
            allocator<pair<string, T>>,
        >,
    >,
    __args: *mut pair<string, T>,
) -> pair<
    __tree_iterator<__value_type<string, T>, *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>>,
        __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_e8e27::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_string_ref_T_106_24941<T: Copy, _Args1: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
        allocator<pair<string, T>>,
        *mut string,
        _Args1,
        __Cr___tree_16ad7<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
            allocator<pair<string, T>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<string, T>,
        __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
        allocator<pair<string, T>>,
        *mut string,
        _Args1,
        __Cr___tree_16ad7<
            __value_type<string, T>,
            __map_value_compare<string, pair<string, T>, __Cr_less_755af<string>>,
            allocator<pair<string, T>>,
        >,
    >,
    __args: *mut string,
    __args_4: *mut T,
) -> pair<
    __tree_iterator<__value_type<string, T>, *mut __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>>>,
        __Cr___tree_node_c55ed<__value_type<string, T>, pair<string, T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_string_ref_T_68_67433::<T, _Args1>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "redline")]
pub unsafe fn __try_key_extraction_Lambda_Lambda_string_ref_Entry_ref_106<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<string, SelectorRegistry_Entry<T>>,
        __map_value_compare<string, pair<string, SelectorRegistry_Entry<T>>, __Cr_less_755af<string>>,
        allocator<pair<string, SelectorRegistry_Entry<T>>>,
        *mut string,
        SelectorRegistry_Entry<T>,
        __Cr___tree_16ad7<
            __value_type<string, SelectorRegistry_Entry<T>>,
            __map_value_compare<string, pair<string, SelectorRegistry_Entry<T>>, __Cr_less_755af<string>>,
            allocator<pair<string, SelectorRegistry_Entry<T>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<string, SelectorRegistry_Entry<T>>,
        __map_value_compare<string, pair<string, SelectorRegistry_Entry<T>>, __Cr_less_755af<string>>,
        allocator<pair<string, SelectorRegistry_Entry<T>>>,
        *mut string,
        SelectorRegistry_Entry<T>,
        __Cr___tree_16ad7<
            __value_type<string, SelectorRegistry_Entry<T>>,
            __map_value_compare<string, pair<string, SelectorRegistry_Entry<T>>, __Cr_less_755af<string>>,
            allocator<pair<string, SelectorRegistry_Entry<T>>>,
        >,
    >,
    __args: *mut string,
    __args_4: *mut SelectorRegistry_Entry<T>,
) -> pair<
    __tree_iterator<
        __value_type<string, SelectorRegistry_Entry<T>>,
        *mut __Cr___tree_node_c55ed<
            __value_type<string, SelectorRegistry_Entry<T>>,
            pair<string, SelectorRegistry_Entry<T>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<string, SelectorRegistry_Entry<T>>,
            pair<string, SelectorRegistry_Entry<T>>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<string, SelectorRegistry_Entry<T>>,
                    pair<string, SelectorRegistry_Entry<T>>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<string, SelectorRegistry_Entry<T>>,
            pair<string, SelectorRegistry_Entry<T>>,
        >,
    >: rt::Destroy,
{
    __try_key_extraction_impl___priority_tag_1_Lambda_Lambda_string_ref_Entry::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_u_f6061<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            u32,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_hash_27b25<u32>,
            __Cr_equal_to_7c429<u32>,
        >,
        __unordered_map_equal<
            u32,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<u32>,
            __Cr_hash_27b25<u32>,
        >,
        allocator<pair<u32, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const u32>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                u32,
                pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_27b25<u32>,
                __Cr_equal_to_7c429<u32>,
            >,
            __unordered_map_equal<
                u32,
                pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<u32>,
                __Cr_hash_27b25<u32>,
            >,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            u32,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_hash_27b25<u32>,
            __Cr_equal_to_7c429<u32>,
        >,
        __unordered_map_equal<
            u32,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<u32>,
            __Cr_hash_27b25<u32>,
        >,
        allocator<pair<u32, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const u32>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                u32,
                pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_hash_27b25<u32>,
                __Cr_equal_to_7c429<u32>,
            >,
            __unordered_map_equal<
                u32,
                pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<u32>,
                __Cr_hash_27b25<u32>,
            >,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const u32>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                    pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<u32, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<u32, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_0e77b::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_u32_ref_T_106_6ec55<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<u32, T>,
        __unordered_map_hasher<u32, pair<u32, T>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>,
        __unordered_map_equal<u32, pair<u32, T>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>,
        allocator<pair<u32, T>>,
        *mut u32,
        *mut T,
        __Cr___hash_table_761e3<
            __hash_value_type<u32, T>,
            __unordered_map_hasher<u32, pair<u32, T>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>,
            __unordered_map_equal<u32, pair<u32, T>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>,
            pair<u32, T>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<u32, T>,
        __unordered_map_hasher<u32, pair<u32, T>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>,
        __unordered_map_equal<u32, pair<u32, T>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>,
        allocator<pair<u32, T>>,
        *mut u32,
        *mut T,
        __Cr___hash_table_761e3<
            __hash_value_type<u32, T>,
            __unordered_map_hasher<u32, pair<u32, T>, __Cr_hash_27b25<u32>, __Cr_equal_to_7c429<u32>>,
            __unordered_map_equal<u32, pair<u32, T>, __Cr_equal_to_7c429<u32>, __Cr_hash_27b25<u32>>,
            pair<u32, T>,
        >,
    >,
    __args: *mut u32,
    __args_4: *mut T,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<u32, T>, pair<u32, T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<u32, T>, pair<u32, T>>>>,
        __hash_node<__hash_value_type<u32, T>, pair<u32, T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_u32_ref_T_68_96ac3::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_u_79125<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
        __map_value_compare<
            u32,
            pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            __Cr_less_755af<u32>,
        >,
        allocator<pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>>,
        __Cr_tuple_39ed7<*const u32>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            __map_value_compare<
                u32,
                pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                __Cr_less_755af<u32>,
            >,
            allocator<pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
        __map_value_compare<
            u32,
            pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            __Cr_less_755af<u32>,
        >,
        allocator<pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>>,
        __Cr_tuple_39ed7<*const u32>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            __map_value_compare<
                u32,
                pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                __Cr_less_755af<u32>,
            >,
            allocator<pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const u32>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
        *mut __Cr___tree_node_c55ed<
            __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                    pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
            pair<u32, __Cr_vector_a38e9<pair<u32, T>, allocator<pair<u32, T>>>>,
        >,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_c953d::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_a20e7<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<u32, T>,
        __map_value_compare<u32, pair<u32, T>, __Cr_less_755af<u32>>,
        allocator<pair<u32, T>>,
        pair<u32, T>,
        __Cr___tree_16ad7<
            __value_type<u32, T>,
            __map_value_compare<u32, pair<u32, T>, __Cr_less_755af<u32>>,
            allocator<pair<u32, T>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<u32, T>,
        __map_value_compare<u32, pair<u32, T>, __Cr_less_755af<u32>>,
        allocator<pair<u32, T>>,
        pair<u32, T>,
        __Cr___tree_16ad7<
            __value_type<u32, T>,
            __map_value_compare<u32, pair<u32, T>, __Cr_less_755af<u32>>,
            allocator<pair<u32, T>>,
        >,
    >,
    __args: *mut pair<u32, T>,
) -> pair<__tree_iterator<__value_type<u32, T>, *mut __Cr___tree_node_51565<__value_type<u32, T>, pair<u32, T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_51565<__value_type<u32, T>, pair<u32, T>>,
        __tree_node_destructor<allocator<__Cr___tree_node_51565<__value_type<u32, T>, pair<u32, T>>>>,
        __Cr___tree_node_51565<__value_type<u32, T>, pair<u32, T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_674d5::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_u32_ref_T_106_87bdd<_Args1: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<u32, _Args1>,
        __map_value_compare<u32, pair<u32, _Args1>, __Cr_less_755af<u32>>,
        allocator<pair<u32, _Args1>>,
        *mut u32,
        _Args1,
        __Cr___tree_16ad7<
            __value_type<u32, _Args1>,
            __map_value_compare<u32, pair<u32, _Args1>, __Cr_less_755af<u32>>,
            allocator<pair<u32, _Args1>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<u32, _Args1>,
        __map_value_compare<u32, pair<u32, _Args1>, __Cr_less_755af<u32>>,
        allocator<pair<u32, _Args1>>,
        *mut u32,
        _Args1,
        __Cr___tree_16ad7<
            __value_type<u32, _Args1>,
            __map_value_compare<u32, pair<u32, _Args1>, __Cr_less_755af<u32>>,
            allocator<pair<u32, _Args1>>,
        >,
    >,
    __args: *mut u32,
    __args_4: *mut _Args1,
) -> pair<
    __tree_iterator<
        __value_type<u32, _Args1>,
        *mut __Cr___tree_node_51565<__value_type<u32, _Args1>, pair<u32, _Args1>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_51565<__value_type<u32, _Args1>, pair<u32, _Args1>>,
        __tree_node_destructor<allocator<__Cr___tree_node_51565<__value_type<u32, _Args1>, pair<u32, _Args1>>>>,
        __Cr___tree_node_51565<__value_type<u32, _Args1>, pair<u32, _Args1>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_u32_ref_T_68_20523::<_Args1>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

pub unsafe fn __try_key_extraction_usize_Lambda_Lambda_usize_ref(
    __with_key: __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_792_d170b,
    __without_key: __Cr___hash_table_usize_hash_usize_091a___emplace_unique_usize_ref_Lambda_841_3a039,
    __args: *const usize,
) -> pair<__hash_iterator___hash_node_usize_void_ptr_ptr, bool> {
    __try_key_extraction_impl_usize_a4db(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_50d5d<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
        allocator<pair<usize, T>>,
        pair<usize, T>,
        __Cr___hash_table_761e3<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
            pair<usize, T>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
        allocator<pair<usize, T>>,
        pair<usize, T>,
        __Cr___hash_table_761e3<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
            pair<usize, T>,
        >,
    >,
    __args: *mut pair<usize, T>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_a2b71::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_usize_ref_T_106_820a7<T: Copy, _Args0: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
        allocator<pair<usize, T>>,
        _Args0,
        *mut T,
        __Cr___hash_table_761e3<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
            pair<usize, T>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<usize, T>,
        __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
        __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
        allocator<pair<usize, T>>,
        _Args0,
        *mut T,
        __Cr___hash_table_761e3<
            __hash_value_type<usize, T>,
            __unordered_map_hasher<usize, pair<usize, T>, __Cr_hash_27b25<usize>, __Cr_equal_to_7c429<usize>>,
            __unordered_map_equal<usize, pair<usize, T>, __Cr_equal_to_7c429<usize>, __Cr_hash_27b25<usize>>,
            pair<usize, T>,
        >,
    >,
    __args: *mut usize,
    __args_4: *mut T,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<usize, T>, pair<usize, T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<usize, T>, pair<usize, T>>>>,
        __hash_node<__hash_value_type<usize, T>, pair<usize, T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_usize_ref_T_68_214d9::<T, _Args0>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

pub unsafe fn __try_key_extraction_Lambda_Lambda_usize_ref_106<_Args0: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        usize,
        __Cr_hash_27b25<usize>,
        __Cr_equal_to_7c429<usize>,
        allocator<usize>,
        _Args0,
        __hash_table_usize_hash_usize_091a,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        usize,
        __Cr_hash_27b25<usize>,
        __Cr_equal_to_7c429<usize>,
        allocator<usize>,
        _Args0,
        __hash_table_usize_hash_usize_091a,
    >,
    __args: *mut usize,
) -> pair<__hash_iterator___hash_node_usize_void_ptr_ptr, bool> {
    __try_key_extraction_impl___priority_tag_1_Lambda_Lambda_usize_ref_43::<_Args0>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_Lambda_Lambda_usize_ref_JitPage_ptr_ref_106<_Args0: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<usize, *mut ThreadIsolation_JitPage>,
        __map_value_compare_usize_a947,
        ThreadIsolation_StlAllocator_pair_const_usize_JitPage_ptr,
        _Args0,
        *mut *mut ThreadIsolation_JitPage,
        __tree_9fc5,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<usize, *mut ThreadIsolation_JitPage>,
        __map_value_compare_usize_a947,
        ThreadIsolation_StlAllocator_pair_const_usize_JitPage_ptr,
        _Args0,
        *mut *mut ThreadIsolation_JitPage,
        __tree_9fc5,
    >,
    __args: *mut usize,
    __args_4: *mut *mut ThreadIsolation_JitPage,
) -> pair<__tree_iterator_1fab, bool> {
    __try_key_extraction_impl___priority_tag_1_Lambda_Lambda_usize_ref_JitPag::<_Args0>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_usize_ref_T_106_416cb<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<usize, *mut T>,
        __map_value_compare<usize, pair<usize, *mut T>, __Cr_less_755af<usize>>,
        ZoneAllocator<pair<usize, *mut T>>,
        *mut usize,
        *mut *mut T,
        __Cr___tree_07227<
            __value_type<usize, *mut T>,
            __map_value_compare<usize, pair<usize, *mut T>, __Cr_less_755af<usize>>,
            ZoneAllocator<pair<usize, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<usize, *mut T>,
        __map_value_compare<usize, pair<usize, *mut T>, __Cr_less_755af<usize>>,
        ZoneAllocator<pair<usize, *mut T>>,
        *mut usize,
        *mut *mut T,
        __Cr___tree_07227<
            __value_type<usize, *mut T>,
            __map_value_compare<usize, pair<usize, *mut T>, __Cr_less_755af<usize>>,
            ZoneAllocator<pair<usize, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>>,
        >,
    >,
    __args: *mut usize,
    __args_4: *mut *mut T,
) -> pair<
    __tree_iterator<
        __value_type<usize, *mut T>,
        *mut __Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>>>,
        __Cr___tree_node_c55ed<__value_type<usize, *mut T>, pair<usize, *mut T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_usize_ref_T_68_57691::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

pub unsafe fn __try_key_extraction_Region_ptr_4158(
    __with_key: __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1078,
    __without_key: __tree_Region_ptr_83a4___emplace_unique_Region_ptr_ref_Lambda_1090,
    __args: *const *mut RegionAllocator_Region,
) -> pair<__tree_iterator_Region_ptr_6d94, bool> {
    __try_key_extraction_impl_Region_ptr_9d2c(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_Region_ptr_fa24(
    __with_key: __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1078,
    __without_key: __tree_Region_ptr_aff2___emplace_unique_Region_ptr_ref_Lambda_1090,
    __args: *const *mut RegionAllocator_Region,
) -> pair<__tree_iterator_Region_ptr_6d94, bool> {
    __try_key_extraction_impl_Region_ptr_2122(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_Vector_u32_ref<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type_Vector_const_u32_Tree_ptr,
        __map_value_compare_Vector_const_u32_3f02,
        ZoneAllocator<pair_const_Vector_const_u32_Tree_ptr>,
        base_Vector_02473<u32>,
        *mut T,
        __tree_48ae,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type_Vector_const_u32_Tree_ptr,
        __map_value_compare_Vector_const_u32_3f02,
        ZoneAllocator<pair_const_Vector_const_u32_Tree_ptr>,
        base_Vector_02473<u32>,
        *mut T,
        __tree_48ae,
    >,
    __args: *mut base_Vector_02473<u32>,
    __args_4: *mut *mut Tree,
) -> pair<__tree_iterator_8fad, bool> {
    __try_key_extraction_impl___priority_tag_0_Lambda_Lambda_Vector_u32_ref_T::<T>(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_92d3d(
    __with_key: __Cr___hash_table_Builtin_9c68___emplace_unique_Builtin_ref_Lambda_792_81f3c,
    __without_key: __Cr___hash_table_Builtin_9c68___emplace_unique_Builtin_ref_Lambda_841_c7de2,
    __args: *const i32,
) -> pair<__hash_iterator___hash_node_i32_void_ptr_ptr, bool> {
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_58eab(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_Builtin_ref<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        __unordered_map_hasher<
            Builtin,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
            __Cr_hash_27b25<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            Builtin,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
            __Cr_equal_to_7c429<i32>,
            __Cr_hash_27b25<i32>,
        >,
        allocator<pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>>,
        *mut Builtin,
        __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
        __Cr___hash_table_761e3<
            __hash_value_type<
                Builtin,
                __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            >,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        __unordered_map_hasher<
            Builtin,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
            __Cr_hash_27b25<i32>,
            __Cr_equal_to_7c429<i32>,
        >,
        __unordered_map_equal<
            Builtin,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
            __Cr_equal_to_7c429<i32>,
            __Cr_hash_27b25<i32>,
        >,
        allocator<pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>>,
        *mut Builtin,
        __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
        __Cr___hash_table_761e3<
            __hash_value_type<
                Builtin,
                __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            >,
            __unordered_map_hasher<
                Builtin,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                __Cr_hash_27b25<i32>,
                __Cr_equal_to_7c429<i32>,
            >,
            __unordered_map_equal<
                Builtin,
                pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                __Cr_equal_to_7c429<i32>,
                __Cr_hash_27b25<i32>,
            >,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        >,
    >,
    __args: *mut Builtin,
    __args_4: *mut __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<
                Builtin,
                __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            >,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<
                Builtin,
                __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            >,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<
                        Builtin,
                        __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
                    >,
                    pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<
                Builtin,
                __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>,
            >,
            pair<Builtin, __Cr_unordered_map_1adad<i32, T, __Cr_hash_27b25<i32>, __Cr_equal_to_7c429<i32>>>,
        >,
    >: rt::Destroy,
{
    __try_key_extraction_impl_Builtin_ref::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_T_tuple_ba541<T: Copy, U: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_hash_1c9ed<*mut T>,
            __Cr_equal_to_7c429<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_equal_to_7c429<*mut T>,
            __Cr_hash_1c9ed<*mut T>,
        >,
        allocator<pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>>,
        __Cr_tuple_39ed7<*const *mut T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_hash_1c9ed<*mut T>,
                __Cr_equal_to_7c429<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_equal_to_7c429<*mut T>,
                __Cr_hash_1c9ed<*mut T>,
            >,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        __unordered_map_hasher<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_hash_1c9ed<*mut T>,
            __Cr_equal_to_7c429<*mut T>,
        >,
        __unordered_map_equal<
            *mut T,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __Cr_equal_to_7c429<*mut T>,
            __Cr_hash_1c9ed<*mut T>,
        >,
        allocator<pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>>,
        __Cr_tuple_39ed7<*const *mut T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            __unordered_map_hasher<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_hash_1c9ed<*mut T>,
                __Cr_equal_to_7c429<*mut T>,
            >,
            __unordered_map_equal<
                *mut T,
                pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                __Cr_equal_to_7c429<*mut T>,
                __Cr_hash_1c9ed<*mut T>,
            >,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const *mut T>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                    pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
            pair<*mut T, __Cr_unique_ptr_3dab3<U, __Cr_default_delete_b7b17<U>>>,
        >,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_230a1::<T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_T_tuple_fb7a9<T: Copy, U: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<*mut T, *mut U>,
        __unordered_map_hasher<*mut T, pair<*mut T, *mut U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, *mut U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, *mut U>>,
        __Cr_tuple_39ed7<*const *mut T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, *mut U>,
            __unordered_map_hasher<*mut T, pair<*mut T, *mut U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, *mut U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, *mut U>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<*mut T, *mut U>,
        __unordered_map_hasher<*mut T, pair<*mut T, *mut U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, *mut U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, *mut U>>,
        __Cr_tuple_39ed7<*const *mut T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, *mut U>,
            __unordered_map_hasher<*mut T, pair<*mut T, *mut U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, *mut U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, *mut U>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const *mut T>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, *mut U>, pair<*mut T, *mut U>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*mut T, *mut U>, pair<*mut T, *mut U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, *mut U>, pair<*mut T, *mut U>>>>,
        __hash_node<__hash_value_type<*mut T, *mut U>, pair<*mut T, *mut U>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_db987::<T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_df753<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<*mut T, FutexWaitList_HeadAndTail>,
        __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        *const pair<*mut T, FutexWaitList_HeadAndTail>,
        __Cr___tree_16ad7<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<*mut T, FutexWaitList_HeadAndTail>,
        __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        *const pair<*mut T, FutexWaitList_HeadAndTail>,
        __Cr___tree_16ad7<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        >,
    >,
    __args: *const pair<*mut T, FutexWaitList_HeadAndTail>,
) -> pair<
    __tree_iterator<
        __value_type<*mut T, FutexWaitList_HeadAndTail>,
        *mut __Cr___tree_node_c55ed<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            pair<*mut T, FutexWaitList_HeadAndTail>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            pair<*mut T, FutexWaitList_HeadAndTail>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<*mut T, FutexWaitList_HeadAndTail>,
                    pair<*mut T, FutexWaitList_HeadAndTail>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            pair<*mut T, FutexWaitList_HeadAndTail>,
        >,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_caca7::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_a9f7d<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<*mut T, FutexWaitList_HeadAndTail>,
        __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        pair<*mut T, FutexWaitList_HeadAndTail>,
        __Cr___tree_16ad7<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<*mut T, FutexWaitList_HeadAndTail>,
        __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
        allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        pair<*mut T, FutexWaitList_HeadAndTail>,
        __Cr___tree_16ad7<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            __map_value_compare<*mut T, pair<*mut T, FutexWaitList_HeadAndTail>, __Cr_less_755af<*mut T>>,
            allocator<pair<*mut T, FutexWaitList_HeadAndTail>>,
        >,
    >,
    __args: *mut pair<*mut T, FutexWaitList_HeadAndTail>,
) -> pair<
    __tree_iterator<
        __value_type<*mut T, FutexWaitList_HeadAndTail>,
        *mut __Cr___tree_node_c55ed<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            pair<*mut T, FutexWaitList_HeadAndTail>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            pair<*mut T, FutexWaitList_HeadAndTail>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<*mut T, FutexWaitList_HeadAndTail>,
                    pair<*mut T, FutexWaitList_HeadAndTail>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<*mut T, FutexWaitList_HeadAndTail>,
            pair<*mut T, FutexWaitList_HeadAndTail>,
        >,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_fc263::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "unittests")]
pub unsafe fn __try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_M<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        __map_value_compare<
            MachineRepresentation,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_less_755af<u8>,
        >,
        allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const u8>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                MachineRepresentation,
                pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<u8>,
            >,
            allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        __map_value_compare<
            MachineRepresentation,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_less_755af<u8>,
        >,
        allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const u8>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                MachineRepresentation,
                pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<u8>,
            >,
            allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const u8>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        *mut __Cr___tree_node_c55ed<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                    pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_6f3a1::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "unittests")]
pub unsafe fn __try_key_extraction_MachineRepresentation_ref<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        __map_value_compare<
            MachineRepresentation,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_less_755af<u8>,
        >,
        allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        *mut MachineRepresentation,
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr___tree_16ad7<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                MachineRepresentation,
                pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<u8>,
            >,
            allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        __map_value_compare<
            MachineRepresentation,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_less_755af<u8>,
        >,
        allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        *mut MachineRepresentation,
        __Cr_vector_a38e9<T, allocator<T>>,
        __Cr___tree_16ad7<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                MachineRepresentation,
                pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<u8>,
            >,
            allocator<pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >,
    __args: *mut MachineRepresentation,
    __args_4: *mut __Cr_vector_a38e9<T, allocator<T>>,
) -> pair<
    __tree_iterator<
        __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        *mut __Cr___tree_node_c55ed<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                    pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<MachineRepresentation, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >: rt::Destroy,
{
    __try_key_extraction_impl_MachineRepresentation_ref::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_T_106_7d46b<T: Copy, U: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, U>>,
        *mut *mut T,
        *mut U,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, U>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, U>>,
        *mut *mut T,
        *mut U,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, U>,
        >,
    >,
    __args: *mut *mut T,
    __args_4: *mut U,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>,
        __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_T_68_8dfed::<T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_Segment_ref<T: Copy, const N: usize>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        SegmentedTable_Segment<T, N>,
        __Cr_less_755af<SegmentedTable_Segment<T, N>>,
        allocator<SegmentedTable_Segment<T, N>>,
        *const SegmentedTable_Segment<T, N>,
        __Cr___tree_16ad7<
            SegmentedTable_Segment<T, N>,
            __Cr_less_755af<SegmentedTable_Segment<T, N>>,
            allocator<SegmentedTable_Segment<T, N>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        SegmentedTable_Segment<T, N>,
        __Cr_less_755af<SegmentedTable_Segment<T, N>>,
        allocator<SegmentedTable_Segment<T, N>>,
        *const SegmentedTable_Segment<T, N>,
        __Cr___tree_16ad7<
            SegmentedTable_Segment<T, N>,
            __Cr_less_755af<SegmentedTable_Segment<T, N>>,
            allocator<SegmentedTable_Segment<T, N>>,
        >,
    >,
    __args: *const SegmentedTable_Segment<T, N>,
) -> pair<
    __tree_iterator<
        SegmentedTable_Segment<T, N>,
        *mut __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
        __tree_node_destructor<
            allocator<__Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>>,
        >,
        __Cr___tree_node_51565<SegmentedTable_Segment<T, N>, SegmentedTable_Segment<T, N>>,
    >: rt::Destroy,
{
    __try_key_extraction_impl_Segment_ref::<T, N>(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_Lambda_Lambda_Tagged_HeapObject_ref_T_106<T: Copy, _Args0: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<Tagged_HeapObject, T>,
        __unordered_map_hasher<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_Hasher, Object_KeyEqualSafe>,
        __unordered_map_equal<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_KeyEqualSafe, Object_Hasher>,
        allocator<pair<Tagged_HeapObject, T>>,
        _Args0,
        *mut T,
        __Cr___hash_table_761e3<
            __hash_value_type<Tagged_HeapObject, T>,
            __unordered_map_hasher<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_Hasher, Object_KeyEqualSafe>,
            __unordered_map_equal<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_KeyEqualSafe, Object_Hasher>,
            pair<Tagged_HeapObject, T>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<Tagged_HeapObject, T>,
        __unordered_map_hasher<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_Hasher, Object_KeyEqualSafe>,
        __unordered_map_equal<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_KeyEqualSafe, Object_Hasher>,
        allocator<pair<Tagged_HeapObject, T>>,
        _Args0,
        *mut T,
        __Cr___hash_table_761e3<
            __hash_value_type<Tagged_HeapObject, T>,
            __unordered_map_hasher<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_Hasher, Object_KeyEqualSafe>,
            __unordered_map_equal<Tagged_HeapObject, pair<Tagged_HeapObject, T>, Object_KeyEqualSafe, Object_Hasher>,
            pair<Tagged_HeapObject, T>,
        >,
    >,
    __args: *mut Tagged_HeapObject,
    __args_4: *mut T,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<Tagged_HeapObject, T>, pair<Tagged_HeapObject, T>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<Tagged_HeapObject, T>, pair<Tagged_HeapObject, T>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<Tagged_HeapObject, T>, pair<Tagged_HeapObject, T>>>,
        >,
        __hash_node<__hash_value_type<Tagged_HeapObject, T>, pair<Tagged_HeapObject, T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_Tagged_HeapObjec_22697::<T, _Args0>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_Lambda_Lambda_Tagged_HeapObject_ref_NativeConte<_Args0: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo>,
        __unordered_map_hasher_c9dc,
        __unordered_map_equal_6fa2,
        allocator_02e6,
        _Args0,
        V8HeapExplorer_NativeContextTagInfo,
        __hash_table_485b,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo>,
        __unordered_map_hasher_c9dc,
        __unordered_map_equal_6fa2,
        allocator_02e6,
        _Args0,
        V8HeapExplorer_NativeContextTagInfo,
        __hash_table_485b,
    >,
    __args: *mut Tagged_HeapObject,
    __args_4: *mut V8HeapExplorer_NativeContextTagInfo,
) -> pair_1fb2 {
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_Tagged_HeapObjec_94389::<_Args0>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_T_106_23169<T: Copy, U: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<*mut ZoneObject, *mut AstNodeSourceRanges>,
        __map_value_compare_ZoneObject_ptr_b853,
        ZoneAllocator_70c4,
        *mut *mut T,
        *mut *mut U,
        __tree_3773,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<*mut ZoneObject, *mut AstNodeSourceRanges>,
        __map_value_compare_ZoneObject_ptr_b853,
        ZoneAllocator_70c4,
        *mut *mut T,
        *mut *mut U,
        __tree_3773,
    >,
    __args: *mut *mut T,
    __args_4: *mut *mut U,
) -> pair<__tree_iterator_914e, bool> {
    __try_key_extraction_impl___priority_tag_0_Lambda_Lambda_T_T_32::<T, U>(
        __priority_tag_0 { _empty: 0 },
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_9d15f<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<MoveKey, T>,
        __map_value_compare<MoveKey, pair<MoveKey, T>, __Cr_less_755af<MoveKey>>,
        ZoneAllocator<pair<MoveKey, T>>,
        pair<MoveKey, T>,
        __Cr___tree_07227<
            __value_type<MoveKey, T>,
            __map_value_compare<MoveKey, pair<MoveKey, T>, __Cr_less_755af<MoveKey>>,
            ZoneAllocator<pair<MoveKey, T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<MoveKey, T>, pair<MoveKey, T>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<MoveKey, T>,
        __map_value_compare<MoveKey, pair<MoveKey, T>, __Cr_less_755af<MoveKey>>,
        ZoneAllocator<pair<MoveKey, T>>,
        pair<MoveKey, T>,
        __Cr___tree_07227<
            __value_type<MoveKey, T>,
            __map_value_compare<MoveKey, pair<MoveKey, T>, __Cr_less_755af<MoveKey>>,
            ZoneAllocator<pair<MoveKey, T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<MoveKey, T>, pair<MoveKey, T>>>,
        >,
    >,
    __args: *mut pair<MoveKey, T>,
) -> pair<
    __tree_iterator<__value_type<MoveKey, T>, *mut __Cr___tree_node_c55ed<__value_type<MoveKey, T>, pair<MoveKey, T>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<MoveKey, T>, pair<MoveKey, T>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<MoveKey, T>, pair<MoveKey, T>>>>,
        __Cr___tree_node_c55ed<__value_type<MoveKey, T>, pair<MoveKey, T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_58845::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_HeapObjectRef_ref<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<HeapObjectRef, *mut T>,
        __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut T>, __Cr_less_755af<HeapObjectRef>>,
        ZoneAllocator<pair<HeapObjectRef, *mut T>>,
        *mut HeapObjectRef,
        *mut *mut T,
        __Cr___tree_07227<
            __value_type<HeapObjectRef, *mut T>,
            __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut T>, __Cr_less_755af<HeapObjectRef>>,
            ZoneAllocator<pair<HeapObjectRef, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<HeapObjectRef, *mut T>,
        __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut T>, __Cr_less_755af<HeapObjectRef>>,
        ZoneAllocator<pair<HeapObjectRef, *mut T>>,
        *mut HeapObjectRef,
        *mut *mut T,
        __Cr___tree_07227<
            __value_type<HeapObjectRef, *mut T>,
            __map_value_compare<HeapObjectRef, pair<HeapObjectRef, *mut T>, __Cr_less_755af<HeapObjectRef>>,
            ZoneAllocator<pair<HeapObjectRef, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>>,
        >,
    >,
    __args: *mut HeapObjectRef,
    __args_4: *mut *mut T,
) -> pair<
    __tree_iterator<
        __value_type<HeapObjectRef, *mut T>,
        *mut __Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>,
        __tree_node_destructor<
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>>,
        >,
        __Cr___tree_node_c55ed<__value_type<HeapObjectRef, *mut T>, pair<HeapObjectRef, *mut T>>,
    >: rt::Destroy,
{
    __try_key_extraction_impl_HeapObjectRef_ref::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_c6257<T: Copy, U: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        pair<*mut T, U>,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        pair<*mut T, U>,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >,
    __args: *mut pair<*mut T, U>,
) -> pair<
    __tree_iterator<__value_type<*mut T, U>, *mut __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>>,
        __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_41633::<T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_5ab87<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<InstructionOperand, T>,
        __map_value_compare<InstructionOperand, pair<InstructionOperand, T>, OperandAsKeyLess>,
        ZoneAllocator<pair<InstructionOperand, T>>,
        pair<InstructionOperand, T>,
        __Cr___tree_07227<
            __value_type<InstructionOperand, T>,
            __map_value_compare<InstructionOperand, pair<InstructionOperand, T>, OperandAsKeyLess>,
            ZoneAllocator<pair<InstructionOperand, T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<InstructionOperand, T>, pair<InstructionOperand, T>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<InstructionOperand, T>,
        __map_value_compare<InstructionOperand, pair<InstructionOperand, T>, OperandAsKeyLess>,
        ZoneAllocator<pair<InstructionOperand, T>>,
        pair<InstructionOperand, T>,
        __Cr___tree_07227<
            __value_type<InstructionOperand, T>,
            __map_value_compare<InstructionOperand, pair<InstructionOperand, T>, OperandAsKeyLess>,
            ZoneAllocator<pair<InstructionOperand, T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<InstructionOperand, T>, pair<InstructionOperand, T>>>,
        >,
    >,
    __args: *mut pair<InstructionOperand, T>,
) -> pair<
    __tree_iterator<
        __value_type<InstructionOperand, T>,
        *mut __Cr___tree_node_c55ed<__value_type<InstructionOperand, T>, pair<InstructionOperand, T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<InstructionOperand, T>, pair<InstructionOperand, T>>,
        __tree_node_destructor<
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<InstructionOperand, T>, pair<InstructionOperand, T>>>,
        >,
        __Cr___tree_node_c55ed<__value_type<InstructionOperand, T>, pair<InstructionOperand, T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_6c509::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_51e7f<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<InstructionOperand, *mut Assessment>,
        __map_value_compare_594b,
        ZoneAllocator_62fd,
        pair<InstructionOperand, *mut T>,
        __tree_22e9,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<InstructionOperand, *mut Assessment>,
        __map_value_compare_594b,
        ZoneAllocator_62fd,
        pair<InstructionOperand, *mut T>,
        __tree_22e9,
    >,
    __args: *mut pair<InstructionOperand, *mut T>,
) -> pair<__tree_iterator_02cb, bool> {
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_28473::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_edbd5<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        *mut T,
        __Cr_hash_1c9ed<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
        allocator<*mut T>,
        *mut T,
        __Cr___hash_table_761e3<*mut T, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        *mut T,
        __Cr_hash_1c9ed<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
        allocator<*mut T>,
        *mut T,
        __Cr___hash_table_761e3<*mut T, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>,
    >,
    __args: *mut *mut T,
) -> pair<__hash_iterator<*mut __hash_node<*mut T, *mut T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<*mut T, *mut T>,
        __hash_node_destructor<allocator<__hash_node<*mut T, *mut T>>>,
        __hash_node<*mut T, *mut T>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_70597::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_bd9f7<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        *mut T,
        crate::src::base::hashing::hash<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
        ZoneAllocator<*mut T>,
        *const *mut T,
        __Cr___hash_table_51e7d<*mut T, crate::src::base::hashing::hash<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        *mut T,
        crate::src::base::hashing::hash<*mut T>,
        __Cr_equal_to_7c429<*mut T>,
        ZoneAllocator<*mut T>,
        *const *mut T,
        __Cr___hash_table_51e7d<*mut T, crate::src::base::hashing::hash<*mut T>, __Cr_equal_to_7c429<*mut T>, *mut T>,
    >,
    __args: *const *mut T,
) -> pair<__hash_iterator<*mut __hash_node<*mut T, *mut T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<*mut T, *mut T>,
        __hash_node_destructor<ZoneAllocator<__hash_node<*mut T, *mut T>>>,
        __hash_node<*mut T, *mut T>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_383bf::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_31e7d<T: Copy, U: Copy, _Args0: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        _Args0,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        _Args0,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >,
    __args: *mut pair<*mut T, U>,
) -> pair<
    __tree_iterator<__value_type<*mut T, U>, *mut __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>>,
        __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_5052f::<T, U, _Args0>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_T_106_c8ee3<T: Copy, U: Copy, V: Copy, _Args1: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        *mut V,
        _Args1,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        *mut V,
        _Args1,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >,
    __args: *mut *mut T,
    __args_4: *mut U,
) -> pair<
    __tree_iterator<__value_type<*mut T, U>, *mut __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>>,
        __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_T_68_53a1b::<T, U, V, _Args1>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_Node_ptr_ref<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<*mut Node, T>,
        __map_value_compare<*mut Node, pair<*mut Node, T>, __Cr_less_755af<*mut Node>>,
        ZoneAllocator<pair<*mut Node, T>>,
        *const *mut Node,
        *const T,
        __Cr___tree_07227<
            __value_type<*mut Node, T>,
            __map_value_compare<*mut Node, pair<*mut Node, T>, __Cr_less_755af<*mut Node>>,
            ZoneAllocator<pair<*mut Node, T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut Node, T>, pair<*mut Node, T>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<*mut Node, T>,
        __map_value_compare<*mut Node, pair<*mut Node, T>, __Cr_less_755af<*mut Node>>,
        ZoneAllocator<pair<*mut Node, T>>,
        *const *mut Node,
        *const T,
        __Cr___tree_07227<
            __value_type<*mut Node, T>,
            __map_value_compare<*mut Node, pair<*mut Node, T>, __Cr_less_755af<*mut Node>>,
            ZoneAllocator<pair<*mut Node, T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut Node, T>, pair<*mut Node, T>>>,
        >,
    >,
    __args: *const *mut Node,
    __args_4: *const T,
) -> pair<
    __tree_iterator<
        __value_type<*mut Node, T>,
        *mut __Cr___tree_node_c55ed<__value_type<*mut Node, T>, pair<*mut Node, T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<*mut Node, T>, pair<*mut Node, T>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut Node, T>, pair<*mut Node, T>>>>,
        __Cr___tree_node_c55ed<__value_type<*mut Node, T>, pair<*mut Node, T>>,
    >: rt::Destroy,
{
    __try_key_extraction_impl_Node_ptr_ref::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_6b449<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba457<
        *mut T,
        __Cr_less_755af<*mut T>,
        ZoneAllocator<*mut T>,
        *const *mut T,
        __Cr___tree_07227<
            *mut T,
            __Cr_less_755af<*mut T>,
            ZoneAllocator<*mut T>,
            ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_a8267<
        *mut T,
        __Cr_less_755af<*mut T>,
        ZoneAllocator<*mut T>,
        *const *mut T,
        __Cr___tree_07227<
            *mut T,
            __Cr_less_755af<*mut T>,
            ZoneAllocator<*mut T>,
            ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>,
        >,
    >,
    __args: *const *mut T,
) -> pair<__tree_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>, bool>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<*mut T, *mut T>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>>,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_38783::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_R<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<RpoNumber, *mut T>,
        __map_value_compare<RpoNumber, pair<RpoNumber, *mut T>, __Cr_less_755af<RpoNumber>>,
        ZoneAllocator<pair<RpoNumber, *mut T>>,
        __Cr_tuple_39ed7<*const RpoNumber>,
        __Cr_tuple_ae173,
        __Cr___tree_07227<
            __value_type<RpoNumber, *mut T>,
            __map_value_compare<RpoNumber, pair<RpoNumber, *mut T>, __Cr_less_755af<RpoNumber>>,
            ZoneAllocator<pair<RpoNumber, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<RpoNumber, *mut T>, pair<RpoNumber, *mut T>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<RpoNumber, *mut T>,
        __map_value_compare<RpoNumber, pair<RpoNumber, *mut T>, __Cr_less_755af<RpoNumber>>,
        ZoneAllocator<pair<RpoNumber, *mut T>>,
        __Cr_tuple_39ed7<*const RpoNumber>,
        __Cr_tuple_ae173,
        __Cr___tree_07227<
            __value_type<RpoNumber, *mut T>,
            __map_value_compare<RpoNumber, pair<RpoNumber, *mut T>, __Cr_less_755af<RpoNumber>>,
            ZoneAllocator<pair<RpoNumber, *mut T>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<RpoNumber, *mut T>, pair<RpoNumber, *mut T>>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const RpoNumber>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<RpoNumber, *mut T>,
        *mut __Cr___tree_node_c55ed<__value_type<RpoNumber, *mut T>, pair<RpoNumber, *mut T>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<RpoNumber, *mut T>, pair<RpoNumber, *mut T>>,
        __tree_node_destructor<
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<RpoNumber, *mut T>, pair<RpoNumber, *mut T>>>,
        >,
        __Cr___tree_node_c55ed<__value_type<RpoNumber, *mut T>, pair<RpoNumber, *mut T>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_78453::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_T_106_bbe27<T: Copy, U: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_f72ff<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        *const *mut T,
        *mut U,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_189bb<
        __value_type<*mut T, U>,
        __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
        ZoneAllocator<pair<*mut T, U>>,
        *const *mut T,
        *mut U,
        __Cr___tree_07227<
            __value_type<*mut T, U>,
            __map_value_compare<*mut T, pair<*mut T, U>, __Cr_less_755af<*mut T>>,
            ZoneAllocator<pair<*mut T, U>>,
            ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
        >,
    >,
    __args: *const *mut T,
    __args_4: *mut U,
) -> pair<
    __tree_iterator<__value_type<*mut T, U>, *mut __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>>>,
        __Cr___tree_node_c55ed<__value_type<*mut T, U>, pair<*mut T, U>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_T_68_62203::<T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_OpIndex_ref_T_106_5b07d<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<OpIndex, ZoneVector<*mut T>>,
        __unordered_map_hasher<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            crate::src::base::hashing::hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
        >,
        __unordered_map_equal<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            __Cr_equal_to_7c429<OpIndex>,
            crate::src::base::hashing::hash<OpIndex>,
        >,
        ZoneAllocator<pair<OpIndex, ZoneVector<*mut T>>>,
        *const OpIndex,
        ZoneVector<*mut T>,
        __Cr___hash_table_51e7d<
            __hash_value_type<OpIndex, ZoneVector<*mut T>>,
            __unordered_map_hasher<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                crate::src::base::hashing::hash<OpIndex>,
                __Cr_equal_to_7c429<OpIndex>,
            >,
            __unordered_map_equal<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                __Cr_equal_to_7c429<OpIndex>,
                crate::src::base::hashing::hash<OpIndex>,
            >,
            pair<OpIndex, ZoneVector<*mut T>>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<OpIndex, ZoneVector<*mut T>>,
        __unordered_map_hasher<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            crate::src::base::hashing::hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
        >,
        __unordered_map_equal<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            __Cr_equal_to_7c429<OpIndex>,
            crate::src::base::hashing::hash<OpIndex>,
        >,
        ZoneAllocator<pair<OpIndex, ZoneVector<*mut T>>>,
        *const OpIndex,
        ZoneVector<*mut T>,
        __Cr___hash_table_51e7d<
            __hash_value_type<OpIndex, ZoneVector<*mut T>>,
            __unordered_map_hasher<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                crate::src::base::hashing::hash<OpIndex>,
                __Cr_equal_to_7c429<OpIndex>,
            >,
            __unordered_map_equal<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                __Cr_equal_to_7c429<OpIndex>,
                crate::src::base::hashing::hash<OpIndex>,
            >,
            pair<OpIndex, ZoneVector<*mut T>>,
        >,
    >,
    __args: *const OpIndex,
    __args_4: *mut ZoneVector<*mut T>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
        __hash_node_destructor<
            ZoneAllocator<
                __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >,
        >,
        __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_OpIndex_ref_T_68_8eb2d::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_OpIndex_ref_T_106_b2cdd<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_33a4d<
        __hash_value_type<OpIndex, ZoneVector<*mut T>>,
        __unordered_map_hasher<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            crate::src::base::hashing::hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
        >,
        __unordered_map_equal<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            __Cr_equal_to_7c429<OpIndex>,
            crate::src::base::hashing::hash<OpIndex>,
        >,
        ZoneAllocator<pair<OpIndex, ZoneVector<*mut T>>>,
        *mut OpIndex,
        ZoneVector<*mut T>,
        __Cr___hash_table_51e7d<
            __hash_value_type<OpIndex, ZoneVector<*mut T>>,
            __unordered_map_hasher<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                crate::src::base::hashing::hash<OpIndex>,
                __Cr_equal_to_7c429<OpIndex>,
            >,
            __unordered_map_equal<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                __Cr_equal_to_7c429<OpIndex>,
                crate::src::base::hashing::hash<OpIndex>,
            >,
            pair<OpIndex, ZoneVector<*mut T>>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_955df<
        __hash_value_type<OpIndex, ZoneVector<*mut T>>,
        __unordered_map_hasher<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            crate::src::base::hashing::hash<OpIndex>,
            __Cr_equal_to_7c429<OpIndex>,
        >,
        __unordered_map_equal<
            OpIndex,
            pair<OpIndex, ZoneVector<*mut T>>,
            __Cr_equal_to_7c429<OpIndex>,
            crate::src::base::hashing::hash<OpIndex>,
        >,
        ZoneAllocator<pair<OpIndex, ZoneVector<*mut T>>>,
        *mut OpIndex,
        ZoneVector<*mut T>,
        __Cr___hash_table_51e7d<
            __hash_value_type<OpIndex, ZoneVector<*mut T>>,
            __unordered_map_hasher<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                crate::src::base::hashing::hash<OpIndex>,
                __Cr_equal_to_7c429<OpIndex>,
            >,
            __unordered_map_equal<
                OpIndex,
                pair<OpIndex, ZoneVector<*mut T>>,
                __Cr_equal_to_7c429<OpIndex>,
                crate::src::base::hashing::hash<OpIndex>,
            >,
            pair<OpIndex, ZoneVector<*mut T>>,
        >,
    >,
    __args: *mut OpIndex,
    __args_4: *mut ZoneVector<*mut T>,
) -> pair<
    __hash_iterator<
        *mut __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
        __hash_node_destructor<
            ZoneAllocator<
                __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
            >,
        >,
        __hash_node<__hash_value_type<OpIndex, ZoneVector<*mut T>>, pair<OpIndex, ZoneVector<*mut T>>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_OpIndex_ref_T_68_1f851::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_d7535<T: Copy>(
    __with_key: __tree___insert_range_unique_Lambda_1186<
        *mut T,
        __Cr_less_755af<*mut T>,
        allocator<*mut T>,
        *const *mut T,
        __Cr___tree_16ad7<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >,
    __without_key: __tree___insert_range_unique_Lambda_1202<
        *mut T,
        __Cr_less_755af<*mut T>,
        allocator<*mut T>,
        *const *mut T,
        __Cr___tree_16ad7<*mut T, __Cr_less_755af<*mut T>, allocator<*mut T>>,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >,
    __args: *const *mut T,
) where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<*mut T, *mut T>,
        __tree_node_destructor<allocator<__Cr___tree_node_c55ed<*mut T, *mut T>>>,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_32cb5::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    );
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_0a26d<T: Copy>(
    __with_key: __tree___insert_range_unique_Lambda_1186<
        *mut T,
        __Cr_less_755af<*mut T>,
        ZoneAllocator<*mut T>,
        __tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>,
        __Cr___tree_07227<
            *mut T,
            __Cr_less_755af<*mut T>,
            ZoneAllocator<*mut T>,
            ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>,
        >,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >,
    __without_key: __tree___insert_range_unique_Lambda_1202<
        *mut T,
        __Cr_less_755af<*mut T>,
        ZoneAllocator<*mut T>,
        __tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>,
        __Cr___tree_07227<
            *mut T,
            __Cr_less_755af<*mut T>,
            ZoneAllocator<*mut T>,
            ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>,
        >,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >,
    __args: *const *mut T,
) where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<*mut T, *mut T>,
        __tree_node_destructor<ZoneAllocator<__Cr___tree_node_c55ed<*mut T, *mut T>>>,
        __Cr___tree_node_c55ed<*mut T, *mut T>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_43_15dcd::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    );
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_T_106_fbfa3<T: Copy, U: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_3afdb<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, U>>,
        pair<*mut T, U>,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, U>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_b5cff<
        __hash_value_type<*mut T, U>,
        __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, U>>,
        pair<*mut T, U>,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, U>,
            __unordered_map_hasher<*mut T, pair<*mut T, U>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, U>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, U>,
        >,
    >,
    __args: *mut pair<*mut T, U>,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>>>,
        __hash_node<__hash_value_type<*mut T, U>, pair<*mut T, U>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_T_56_72021::<T, U>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_C<T: Copy, const N: i32>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type_Capture_ptr_ZoneList_i32_ptr,
        __map_value_compare<*mut Capture, pair_6a94, ParserImpl_CaptureNameLess<T, N>>,
        ZoneAllocator<pair_6a94>,
        __Cr_tuple_39ed7<*const *mut Capture>,
        __Cr_tuple_39ed7<*mut *mut ZoneList<i32>>,
        __Cr___tree_07227<
            __value_type_Capture_ptr_ZoneList_i32_ptr,
            __map_value_compare<*mut Capture, pair_6a94, ParserImpl_CaptureNameLess<T, N>>,
            ZoneAllocator<pair_6a94>,
            ZoneAllocator_2b9a,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type_Capture_ptr_ZoneList_i32_ptr,
        __map_value_compare<*mut Capture, pair_6a94, ParserImpl_CaptureNameLess<T, N>>,
        ZoneAllocator<pair_6a94>,
        __Cr_tuple_39ed7<*const *mut Capture>,
        __Cr_tuple_39ed7<*mut *mut ZoneList<i32>>,
        __Cr___tree_07227<
            __value_type_Capture_ptr_ZoneList_i32_ptr,
            __map_value_compare<*mut Capture, pair_6a94, ParserImpl_CaptureNameLess<T, N>>,
            ZoneAllocator<pair_6a94>,
            ZoneAllocator_2b9a,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const *mut Capture>,
    __args_5: *mut __Cr_tuple_39ed7<*mut *mut ZoneList<i32>>,
) -> pair<__tree_iterator_42b5, bool> {
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_17657::<T, N>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "torque_base")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_S_59f17<T: Copy>(
    __with_key: __Cr___tree___emplace_unique_Lambda_1078_ba33b<
        __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        __map_value_compare<SourceId, pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>, __Cr_less_755af<SourceId>>,
        allocator<pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const SourceId>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                SourceId,
                pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<SourceId>,
            >,
            allocator<pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >,
    __without_key: __Cr___tree___emplace_unique_Lambda_1090_9ee13<
        __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        __map_value_compare<SourceId, pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>, __Cr_less_755af<SourceId>>,
        allocator<pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const SourceId>,
        __Cr_tuple_ae173,
        __Cr___tree_16ad7<
            __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            __map_value_compare<
                SourceId,
                pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_less_755af<SourceId>,
            >,
            allocator<pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const SourceId>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<
    __tree_iterator<
        __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        *mut __Cr___tree_node_c55ed<
            __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __Cr___tree_node_c55ed<
            __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __tree_node_destructor<
            allocator<
                __Cr___tree_node_c55ed<
                    __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                    pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >,
        __Cr___tree_node_c55ed<
            __value_type<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<SourceId, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_d0ec3::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_S_706cd<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __unordered_map_hasher<
            String16,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            hash_String16,
            __Cr_equal_to_7c429<String16>,
        >,
        __unordered_map_equal<
            String16,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_equal_to_7c429<String16>,
            hash_String16,
        >,
        allocator<pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        __Cr_tuple_39ed7<*const String16>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __unordered_map_hasher<
                String16,
                pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                hash_String16,
                __Cr_equal_to_7c429<String16>,
            >,
            __unordered_map_equal<
                String16,
                pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_equal_to_7c429<String16>,
                hash_String16,
            >,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        __unordered_map_hasher<
            String16,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            hash_String16,
            __Cr_equal_to_7c429<String16>,
        >,
        __unordered_map_equal<
            String16,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __Cr_equal_to_7c429<String16>,
            hash_String16,
        >,
        allocator<pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>>,
        __Cr_tuple_39ed7<*const String16>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            __unordered_map_hasher<
                String16,
                pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                hash_String16,
                __Cr_equal_to_7c429<String16>,
            >,
            __unordered_map_equal<
                String16,
                pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                __Cr_equal_to_7c429<String16>,
                hash_String16,
            >,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const String16>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                    pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
            pair<String16, __Cr_unique_ptr_3dab3<T, __Cr_default_delete_b7b17<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_e7f69::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_tuple_S_e6623<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            String16,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            hash_String16,
            __Cr_equal_to_7c429<String16>,
        >,
        __unordered_map_equal<
            String16,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<String16>,
            hash_String16,
        >,
        allocator<pair<String16, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const String16>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                String16,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                hash_String16,
                __Cr_equal_to_7c429<String16>,
            >,
            __unordered_map_equal<
                String16,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<String16>,
                hash_String16,
            >,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        __unordered_map_hasher<
            String16,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            hash_String16,
            __Cr_equal_to_7c429<String16>,
        >,
        __unordered_map_equal<
            String16,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            __Cr_equal_to_7c429<String16>,
            hash_String16,
        >,
        allocator<pair<String16, __Cr_vector_a38e9<T, allocator<T>>>>,
        __Cr_tuple_39ed7<*const String16>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            __unordered_map_hasher<
                String16,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                hash_String16,
                __Cr_equal_to_7c429<String16>,
            >,
            __unordered_map_equal<
                String16,
                pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                __Cr_equal_to_7c429<String16>,
                hash_String16,
            >,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const String16>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<
    __hash_iterator<
        *mut __hash_node<
            __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >,
    bool,
>
where
    __Cr_unique_ptr_b539b<
        __hash_node<
            __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
        __hash_node_destructor<
            allocator<
                __hash_node<
                    __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                    pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
                >,
            >,
        >,
        __hash_node<
            __hash_value_type<String16, __Cr_vector_a38e9<T, allocator<T>>>,
            pair<String16, __Cr_vector_a38e9<T, allocator<T>>>,
        >,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_0767d::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

#[cfg(feature = "v8")]
pub unsafe fn __Cr___try_key_extraction_Lambda_Lambda_piecewise_construct_t_ref_T_tuple_3f523<T: Copy>(
    __with_key: __Cr___hash_table___emplace_unique_Lambda_792_2493f<
        __hash_value_type<*mut T, i32>,
        __unordered_map_hasher<*mut T, pair<*mut T, i32>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, i32>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, i32>>,
        __Cr_tuple_39ed7<*const *mut T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, i32>,
            __unordered_map_hasher<*mut T, pair<*mut T, i32>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, i32>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, i32>,
        >,
    >,
    __without_key: __Cr___hash_table___emplace_unique_Lambda_841_7a869<
        __hash_value_type<*mut T, i32>,
        __unordered_map_hasher<*mut T, pair<*mut T, i32>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
        __unordered_map_equal<*mut T, pair<*mut T, i32>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
        allocator<pair<*mut T, i32>>,
        __Cr_tuple_39ed7<*const *mut T>,
        __Cr_tuple_ae173,
        __Cr___hash_table_761e3<
            __hash_value_type<*mut T, i32>,
            __unordered_map_hasher<*mut T, pair<*mut T, i32>, __Cr_hash_1c9ed<*mut T>, __Cr_equal_to_7c429<*mut T>>,
            __unordered_map_equal<*mut T, pair<*mut T, i32>, __Cr_equal_to_7c429<*mut T>, __Cr_hash_1c9ed<*mut T>>,
            pair<*mut T, i32>,
        >,
    >,
    __args: *const piecewise_construct_t,
    __args_4: *mut __Cr_tuple_39ed7<*const *mut T>,
    __args_5: *mut __Cr_tuple_ae173,
) -> pair<__hash_iterator<*mut __hash_node<__hash_value_type<*mut T, i32>, pair<*mut T, i32>>>, bool>
where
    __Cr_unique_ptr_b539b<
        __hash_node<__hash_value_type<*mut T, i32>, pair<*mut T, i32>>,
        __hash_node_destructor<allocator<__hash_node<__hash_value_type<*mut T, i32>, pair<*mut T, i32>>>>,
        __hash_node<__hash_value_type<*mut T, i32>, pair<*mut T, i32>>,
    >: rt::Destroy,
{
    __Cr___try_key_extraction_impl___priority_tag_1_Lambda_Lambda_piecewise_constr_1e41f::<T>(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}
