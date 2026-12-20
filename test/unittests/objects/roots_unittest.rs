// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/roots-unittest.cc

use crate::lib::memory::{
    UniquePtrRootsTestTestHeapNumberListTest, UniquePtrRootsTestTestHeapRootsNotReadOnlyTest,
    UniquePtrRootsTestTestReadOnlyRootsTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check_eq_4, cmp_eq_impl_object, v8_fatal};
use crate::src::common::globals::AllocationSpace;
use crate::src::copies::base::logging;
use crate::src::copies::base::logging::{cmp_eq_impl_allocation_space, cmp_eq_impl_shared_function_info_2, cmp_eq_impl_smi};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TrustedFixedArray, TrustedWeakFixedArray,
    WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::hash_table::RegisteredSymbolTable;
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_info, is_function_template_info, is_function_template_rare_data, is_heap_number,
    is_shared_function_info, is_trusted_object,
};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, inc};
use crate::src::wasm::wasm_objects::WasmDispatchTable;
use crate::test_::unittests::copies::src::base::logging::{cmp_eq_impl_heap_object_object, cmp_ne_impl_allocation_space};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn get_space_from_object(object: TaggedObject) -> AllocationSpace {
    let chunk =
        MemoryChunk::from_heap_object_heap_object(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object));
    if MemoryChunk::in_read_only_space(chunk) {
        return AllocationSpace::RO_SPACE;
    }
    BaseSpace::identity(BasePage::owner(MemoryChunk::metadata(chunk)))
}

/// The following tests check that all the roots accessible via ReadOnlyRoots are
/// in RO_SPACE.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsTestTestReadOnlyRootsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RootsTestTestReadOnlyRootsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let roots = ReadOnlyRoots::from_isolate(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let undefined_value = roots.undefined_value().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(undefined_value.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(undefined_value)");
        let the_hole_value = roots.the_hole_value().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(the_hole_value.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(the_hole_value)");
        let null_value = roots.null_value().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(null_value.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(null_value)");
        let true_value = roots.true_value().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(true_value.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(true_value)");
        let false_value = roots.false_value().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(false_value.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(false_value)");
        let empty_string = roots.empty_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_string)");
        let prototype_string = roots.prototype_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(prototype_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(prototype_string)");
        let name_string = roots.name_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(name_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(name_string)");
        let length_string = roots.length_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(length_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(length_string)");
        let byte_array_map = roots.byte_array_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(byte_array_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(byte_array_map)");
        let fixed_array_map = roots.fixed_array_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(fixed_array_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(fixed_array_map)");
        let fixed_cow_array_map = roots.fixed_cow_array_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(fixed_cow_array_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(fixed_cow_array_map)");
        let fixed_double_array_map = roots.fixed_double_array_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(fixed_double_array_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(fixed_double_array_map)");
        let hash_table_map = roots.hash_table_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(hash_table_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(hash_table_map)");
        let symbol_map = roots.symbol_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(symbol_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(symbol_map)");
        let seq_one_byte_string_map = roots.seq_one_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(seq_one_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(seq_one_byte_string_map)");
        let internalized_one_byte_string_map = roots.internalized_one_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(internalized_one_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(internalized_one_byte_string_map)");
        let shared_function_info_map = roots.shared_function_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(shared_function_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(shared_function_info_map)");
        let cell_map = roots.cell_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(cell_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(cell_map)");
        let global_property_cell_map = roots.global_property_cell_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(global_property_cell_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(global_property_cell_map)");
        let heap_number_map = roots.heap_number_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(heap_number_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(heap_number_map)");
        let transition_array_map = roots.transition_array_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(transition_array_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(transition_array_map)");
        let property_array_map = roots.property_array_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(property_array_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(property_array_map)");
        let weak_fixed_array_map = roots.weak_fixed_array_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(weak_fixed_array_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(weak_fixed_array_map)");
        let empty_enum_cache = roots.empty_enum_cache().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_enum_cache.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_enum_cache)");
        let empty_scope_info = roots.empty_scope_info().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_scope_info.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_scope_info)");
        let empty_property_array = roots.empty_property_array().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_property_array.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_property_array)");
        let empty_fixed_array = roots.empty_fixed_array().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_fixed_array.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_fixed_array)");
        let empty_descriptor_array = roots.empty_descriptor_array().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_descriptor_array.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_descriptor_array)");
        let empty_weak_array_list = roots.empty_weak_array_list().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_weak_array_list.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_weak_array_list)");
        let invalid_prototype_validity_cell = roots.invalid_prototype_validity_cell().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(invalid_prototype_validity_cell.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(invalid_prototype_validity_cell)");
        let many_closures_cell = roots.many_closures_cell().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(many_closures_cell.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(many_closures_cell)");
        let arguments_marker = roots.arguments_marker().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(arguments_marker.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(arguments_marker)");
        let exception = roots.exception().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(exception.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(exception)");
        let hash_table_hole_value = roots.hash_table_hole_value().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(hash_table_hole_value.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(hash_table_hole_value)");
        let optimized_out = roots.optimized_out().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(optimized_out.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(optimized_out)");
        let promise_hole_value = roots.promise_hole_value().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(promise_hole_value.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(promise_hole_value)");
        let property_cell_hole_value = roots.property_cell_hole_value().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(property_cell_hole_value.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(property_cell_hole_value)");
        let stale_register = roots.stale_register().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(stale_register.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(stale_register)");
        let termination_exception = roots.termination_exception().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(termination_exception.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(termination_exception)");
        let tdz_hole_value = roots.tdz_hole_value().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(tdz_hole_value.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(tdz_hole_value)");
        let uninitialized_value = roots.uninitialized_value().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(uninitialized_value.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(uninitialized_value)");
        let meta_map = roots.meta_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(meta_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(meta_map)");
        let weak_homomorphic_fixed_array_map = roots.weak_homomorphic_fixed_array_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(weak_homomorphic_fixed_array_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(weak_homomorphic_fixed_array_map)");
        let free_space_map = roots.free_space_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(free_space_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(free_space_map)");
        let one_pointer_filler_map = roots.one_pointer_filler_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(one_pointer_filler_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(one_pointer_filler_map)");
        let two_pointer_filler_map = roots.two_pointer_filler_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(two_pointer_filler_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(two_pointer_filler_map)");
        let accessor_info_map = roots.accessor_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(accessor_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(accessor_info_map)");
        let array_list_map = roots.array_list_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(array_list_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(array_list_map)");
        let bigint_map = roots.bigint_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(bigint_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(bigint_map)");
        let closure_feedback_cell_array_map = roots.closure_feedback_cell_array_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(closure_feedback_cell_array_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(closure_feedback_cell_array_map)");
        let context_cell_map = roots.context_cell_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(context_cell_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(context_cell_map)");
        let coverage_info_map = roots.coverage_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(coverage_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(coverage_info_map)");
        let dictionary_template_info_map = roots.dictionary_template_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dictionary_template_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dictionary_template_info_map)");
        let double_string_cache_map = roots.double_string_cache_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(double_string_cache_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(double_string_cache_map)");
        let feedback_metadata_map = roots.feedback_metadata_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(feedback_metadata_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(feedback_metadata_map)");
        let feedback_vector_map = roots.feedback_vector_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(feedback_vector_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(feedback_vector_map)");
        let foreign_map = roots.foreign_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(foreign_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(foreign_map)");
        let hash_seed_wrapper_map = roots.hash_seed_wrapper_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(hash_seed_wrapper_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(hash_seed_wrapper_map)");
        let function_template_info_map = roots.function_template_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(function_template_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(function_template_info_map)");
        let global_dictionary_map = roots.global_dictionary_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(global_dictionary_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(global_dictionary_map)");
        let interceptor_info_map = roots.interceptor_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(interceptor_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(interceptor_info_map)");
        let many_closures_cell_map = roots.many_closures_cell_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(many_closures_cell_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(many_closures_cell_map)");
        let mega_dom_handler_map = roots.mega_dom_handler_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(mega_dom_handler_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(mega_dom_handler_map)");
        let module_info_map = roots.module_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(module_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(module_info_map)");
        let name_dictionary_map = roots.name_dictionary_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(name_dictionary_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(name_dictionary_map)");
        let name_to_index_hash_table_map = roots.name_to_index_hash_table_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(name_to_index_hash_table_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(name_to_index_hash_table_map)");
        let no_closures_cell_map = roots.no_closures_cell_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(no_closures_cell_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(no_closures_cell_map)");
        let number_dictionary_map = roots.number_dictionary_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(number_dictionary_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(number_dictionary_map)");
        let object_boilerplate_description_map = roots.object_boilerplate_description_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(object_boilerplate_description_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(object_boilerplate_description_map)");
        let object_template_info_map = roots.object_template_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(object_template_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(object_template_info_map)");
        let one_closure_cell_map = roots.one_closure_cell_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(one_closure_cell_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(one_closure_cell_map)");
        let ordered_hash_map_map = roots.ordered_hash_map_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ordered_hash_map_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ordered_hash_map_map)");
        let ordered_hash_set_map = roots.ordered_hash_set_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ordered_hash_set_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ordered_hash_set_map)");
        let ordered_name_dictionary_map = roots.ordered_name_dictionary_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ordered_name_dictionary_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ordered_name_dictionary_map)");
        let preparse_data_map = roots.preparse_data_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(preparse_data_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(preparse_data_map)");
        let regexp_match_info_map = roots.regexp_match_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(regexp_match_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(regexp_match_info_map)");
        let registered_symbol_table_map = roots.registered_symbol_table_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(registered_symbol_table_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(registered_symbol_table_map)");
        let scope_info_map = roots.scope_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(scope_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(scope_info_map)");
        let script_context_table_map = roots.script_context_table_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(script_context_table_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(script_context_table_map)");
        let sloppy_arguments_elements_map = roots.sloppy_arguments_elements_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(sloppy_arguments_elements_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(sloppy_arguments_elements_map)");
        let simple_name_dictionary_map = roots.simple_name_dictionary_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(simple_name_dictionary_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(simple_name_dictionary_map)");
        let simple_number_dictionary_map = roots.simple_number_dictionary_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(simple_number_dictionary_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(simple_number_dictionary_map)");
        let small_ordered_hash_map_map = roots.small_ordered_hash_map_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(small_ordered_hash_map_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(small_ordered_hash_map_map)");
        let small_ordered_hash_set_map = roots.small_ordered_hash_set_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(small_ordered_hash_set_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(small_ordered_hash_set_map)");
        let small_ordered_name_dictionary_map = roots.small_ordered_name_dictionary_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(small_ordered_name_dictionary_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(small_ordered_name_dictionary_map)");
        let source_text_module_map = roots.source_text_module_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(source_text_module_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(source_text_module_map)");
        let swiss_name_dictionary_map = roots.swiss_name_dictionary_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(swiss_name_dictionary_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(swiss_name_dictionary_map)");
        let synthetic_module_map = roots.synthetic_module_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(synthetic_module_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(synthetic_module_map)");
        let wasm_func_ref_map = roots.wasm_func_ref_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_func_ref_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_func_ref_map)");
        let wasm_null_map = roots.wasm_null_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_null_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_null_map)");
        let wasm_resume_data_map = roots.wasm_resume_data_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_resume_data_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_resume_data_map)");
        let wasm_continuation_object_map = roots.wasm_continuation_object_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_continuation_object_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_continuation_object_map)");
        let wasm_stack_object_map = roots.wasm_stack_object_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_stack_object_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_stack_object_map)");
        let wasm_type_info_map = roots.wasm_type_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_type_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_type_info_map)");
        let weak_array_list_map = roots.weak_array_list_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(weak_array_list_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(weak_array_list_map)");
        let ephemeron_hash_table_map = roots.ephemeron_hash_table_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ephemeron_hash_table_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ephemeron_hash_table_map)");
        let embedder_data_array_map = roots.embedder_data_array_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(embedder_data_array_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(embedder_data_array_map)");
        let weak_cell_map = roots.weak_cell_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(weak_cell_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(weak_cell_map)");
        let uninitialized_heap_number_map = roots.uninitialized_heap_number_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(uninitialized_heap_number_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(uninitialized_heap_number_map)");
        let atom_regexp_data_map = roots.atom_regexp_data_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(atom_regexp_data_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(atom_regexp_data_map)");
        let code_map = roots.code_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(code_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(code_map)");
        let debug_info_map = roots.debug_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(debug_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(debug_info_map)");
        let instruction_stream_map = roots.instruction_stream_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(instruction_stream_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(instruction_stream_map)");
        let interpreter_data_map = roots.interpreter_data_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(interpreter_data_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(interpreter_data_map)");
        let ir_regexp_data_map = roots.ir_regexp_data_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ir_regexp_data_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ir_regexp_data_map)");
        let protected_fixed_array_map = roots.protected_fixed_array_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(protected_fixed_array_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(protected_fixed_array_map)");
        let protected_weak_fixed_array_map = roots.protected_weak_fixed_array_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(protected_weak_fixed_array_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(protected_weak_fixed_array_map)");
        let regexp_data_map = roots.regexp_data_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(regexp_data_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(regexp_data_map)");
        let shared_function_info_wrapper_map = roots.shared_function_info_wrapper_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(shared_function_info_wrapper_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(shared_function_info_wrapper_map)");
        let trusted_foreign_map = roots.trusted_foreign_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(trusted_foreign_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(trusted_foreign_map)");
        let trusted_weak_fixed_array_map = roots.trusted_weak_fixed_array_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(trusted_weak_fixed_array_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(trusted_weak_fixed_array_map)");
        let wasm_capi_function_data_map = roots.wasm_capi_function_data_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_capi_function_data_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_capi_function_data_map)");
        let wasm_dispatch_table_map = roots.wasm_dispatch_table_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_dispatch_table_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_dispatch_table_map)");
        let wasm_dispatch_table_for_imports_map = roots.wasm_dispatch_table_for_imports_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_dispatch_table_for_imports_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_dispatch_table_for_imports_map)");
        let wasm_exported_function_data_map = roots.wasm_exported_function_data_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_exported_function_data_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_exported_function_data_map)");
        let wasm_import_data_map = roots.wasm_import_data_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_import_data_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_import_data_map)");
        let wasm_internal_function_map = roots.wasm_internal_function_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_internal_function_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_internal_function_map)");
        let wasm_suspender_object_map = roots.wasm_suspender_object_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_suspender_object_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_suspender_object_map)");
        let wasm_trusted_instance_data_map = roots.wasm_trusted_instance_data_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_trusted_instance_data_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_trusted_instance_data_map)");
        let bytecode_array_map = roots.bytecode_array_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(bytecode_array_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(bytecode_array_map)");
        let trusted_byte_array_map = roots.trusted_byte_array_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(trusted_byte_array_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(trusted_byte_array_map)");
        let trusted_fixed_array_map = roots.trusted_fixed_array_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(trusted_fixed_array_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(trusted_fixed_array_map)");
        let uncompiled_data_without_preparse_data_map = roots.uncompiled_data_without_preparse_data_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(uncompiled_data_without_preparse_data_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(uncompiled_data_without_preparse_data_map)");
        let uncompiled_data_with_preparse_data_map = roots.uncompiled_data_with_preparse_data_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(uncompiled_data_with_preparse_data_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(uncompiled_data_with_preparse_data_map)");
        let uncompiled_data_without_preparse_data_with_job_map =
            roots.uncompiled_data_without_preparse_data_with_job_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(
                uncompiled_data_without_preparse_data_with_job_map.base,
            )),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"RO_SPACE == GetSpaceFromObject(uncompiled_data_without_preparse_data_with_job_map)"
        );
        let uncompiled_data_with_preparse_data_and_job_map =
            roots.uncompiled_data_with_preparse_data_and_job_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(uncompiled_data_with_preparse_data_and_job_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(uncompiled_data_with_preparse_data_and_job_map)");
        let seq_two_byte_string_map = roots.seq_two_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(seq_two_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(seq_two_byte_string_map)");
        let cons_two_byte_string_map = roots.cons_two_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(cons_two_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(cons_two_byte_string_map)");
        let cons_one_byte_string_map = roots.cons_one_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(cons_one_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(cons_one_byte_string_map)");
        let thin_two_byte_string_map = roots.thin_two_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(thin_two_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(thin_two_byte_string_map)");
        let thin_one_byte_string_map = roots.thin_one_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(thin_one_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(thin_one_byte_string_map)");
        let sliced_two_byte_string_map = roots.sliced_two_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(sliced_two_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(sliced_two_byte_string_map)");
        let sliced_one_byte_string_map = roots.sliced_one_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(sliced_one_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(sliced_one_byte_string_map)");
        let external_two_byte_string_map = roots.external_two_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(external_two_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(external_two_byte_string_map)");
        let external_one_byte_string_map = roots.external_one_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(external_one_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(external_one_byte_string_map)");
        let internalized_two_byte_string_map = roots.internalized_two_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(internalized_two_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(internalized_two_byte_string_map)");
        let external_internalized_two_byte_string_map = roots.external_internalized_two_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(external_internalized_two_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(external_internalized_two_byte_string_map)");
        let external_internalized_one_byte_string_map = roots.external_internalized_one_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(external_internalized_one_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(external_internalized_one_byte_string_map)");
        let uncached_external_internalized_two_byte_string_map =
            roots.uncached_external_internalized_two_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(
                uncached_external_internalized_two_byte_string_map.base,
            )),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"RO_SPACE == GetSpaceFromObject(uncached_external_internalized_two_byte_string_map)"
        );
        let uncached_external_internalized_one_byte_string_map =
            roots.uncached_external_internalized_one_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(
                uncached_external_internalized_one_byte_string_map.base,
            )),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"RO_SPACE == GetSpaceFromObject(uncached_external_internalized_one_byte_string_map)"
        );
        let uncached_external_two_byte_string_map = roots.uncached_external_two_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(uncached_external_two_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(uncached_external_two_byte_string_map)");
        let uncached_external_one_byte_string_map = roots.uncached_external_one_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(uncached_external_one_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(uncached_external_one_byte_string_map)");
        let shared_seq_one_byte_string_map = roots.shared_seq_one_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(shared_seq_one_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(shared_seq_one_byte_string_map)");
        let shared_seq_two_byte_string_map = roots.shared_seq_two_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(shared_seq_two_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(shared_seq_two_byte_string_map)");
        let shared_external_one_byte_string_map = roots.shared_external_one_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(shared_external_one_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(shared_external_one_byte_string_map)");
        let shared_external_two_byte_string_map = roots.shared_external_two_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(shared_external_two_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(shared_external_two_byte_string_map)");
        let shared_uncached_external_one_byte_string_map =
            roots.shared_uncached_external_one_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(shared_uncached_external_one_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(shared_uncached_external_one_byte_string_map)");
        let shared_uncached_external_two_byte_string_map =
            roots.shared_uncached_external_two_byte_string_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(shared_uncached_external_two_byte_string_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(shared_uncached_external_two_byte_string_map)");
        let undefined_map = roots.undefined_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(undefined_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(undefined_map)");
        let null_map = roots.null_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(null_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(null_map)");
        let boolean_map = roots.boolean_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(boolean_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(boolean_map)");
        let hole_map = roots.hole_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(hole_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(hole_map)");
        let descriptor_array_map = roots.descriptor_array_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(descriptor_array_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(descriptor_array_map)");
        let on_heap_basic_block_profiler_data_map = roots.on_heap_basic_block_profiler_data_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(on_heap_basic_block_profiler_data_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(on_heap_basic_block_profiler_data_map)");
        let turbofan_bitset_type_map = roots.turbofan_bitset_type_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(turbofan_bitset_type_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(turbofan_bitset_type_map)");
        let turbofan_union_type_map = roots.turbofan_union_type_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(turbofan_union_type_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(turbofan_union_type_map)");
        let turbofan_range_type_map = roots.turbofan_range_type_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(turbofan_range_type_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(turbofan_range_type_map)");
        let turbofan_heap_constant_type_map = roots.turbofan_heap_constant_type_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(turbofan_heap_constant_type_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(turbofan_heap_constant_type_map)");
        let turbofan_other_number_constant_type_map = roots.turbofan_other_number_constant_type_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(turbofan_other_number_constant_type_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(turbofan_other_number_constant_type_map)");
        let turboshaft_word32range_type_map = roots.turboshaft_word32range_type_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(turboshaft_word32range_type_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(turboshaft_word32range_type_map)");
        let turboshaft_word32set_type_map = roots.turboshaft_word32set_type_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(turboshaft_word32set_type_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(turboshaft_word32set_type_map)");
        let turboshaft_word64range_type_map = roots.turboshaft_word64range_type_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(turboshaft_word64range_type_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(turboshaft_word64range_type_map)");
        let turboshaft_word64set_type_map = roots.turboshaft_word64set_type_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(turboshaft_word64set_type_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(turboshaft_word64set_type_map)");
        let turboshaft_float64range_type_map = roots.turboshaft_float64range_type_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(turboshaft_float64range_type_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(turboshaft_float64range_type_map)");
        let turboshaft_float64set_type_map = roots.turboshaft_float64set_type_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(turboshaft_float64set_type_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(turboshaft_float64set_type_map)");
        let sort_state_map = roots.sort_state_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(sort_state_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(sort_state_map)");
        let wasm_fast_api_call_data_map = roots.wasm_fast_api_call_data_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_fast_api_call_data_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_fast_api_call_data_map)");
        let wasm_string_view_iter_map = roots.wasm_string_view_iter_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_string_view_iter_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_string_view_iter_map)");
        let empty_byte_array = roots.empty_byte_array().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_byte_array.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_byte_array)");
        let empty_object_boilerplate_description = roots.empty_object_boilerplate_description().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_object_boilerplate_description.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_object_boilerplate_description)");
        let empty_array_boilerplate_description = roots.empty_array_boilerplate_description().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_array_boilerplate_description.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_array_boilerplate_description)");
        let empty_closure_feedback_cell_array = roots.empty_closure_feedback_cell_array().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_closure_feedback_cell_array.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_closure_feedback_cell_array)");
        let empty_slow_element_dictionary = roots.empty_slow_element_dictionary().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_slow_element_dictionary.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_slow_element_dictionary)");
        let empty_ordered_hash_map = roots.empty_ordered_hash_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_ordered_hash_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_ordered_hash_map)");
        let empty_ordered_hash_set = roots.empty_ordered_hash_set().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_ordered_hash_set.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_ordered_hash_set)");
        let empty_feedback_metadata = roots.empty_feedback_metadata().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_feedback_metadata.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_feedback_metadata)");
        let empty_property_dictionary = roots.empty_property_dictionary().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_property_dictionary.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_property_dictionary)");
        let empty_ordered_property_dictionary = roots.empty_ordered_property_dictionary().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_ordered_property_dictionary.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_ordered_property_dictionary)");
        let empty_swiss_property_dictionary = roots.empty_swiss_property_dictionary().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_swiss_property_dictionary.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_swiss_property_dictionary)");
        let noop_named_interceptor_info = roots.noop_named_interceptor_info().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(noop_named_interceptor_info.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(noop_named_interceptor_info)");
        let noop_indexed_interceptor_info = roots.noop_indexed_interceptor_info().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(noop_indexed_interceptor_info.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(noop_indexed_interceptor_info)");
        let empty_array_list = roots.empty_array_list().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_array_list.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_array_list)");
        let empty_weak_fixed_array = roots.empty_weak_fixed_array().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_weak_fixed_array.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_weak_fixed_array)");
        let nan_value = roots.nan_value().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(nan_value.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(nan_value)");
        let undefined_nan_value = roots.undefined_nan_value().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(undefined_nan_value.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(undefined_nan_value)");
        let hole_nan_value = roots.hole_nan_value().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(hole_nan_value.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(hole_nan_value)");
        let infinity_value = roots.infinity_value().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(infinity_value.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(infinity_value)");
        let minus_zero_value = roots.minus_zero_value().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(minus_zero_value.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(minus_zero_value)");
        let minus_infinity_value = roots.minus_infinity_value().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(minus_infinity_value.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(minus_infinity_value)");
        let max_safe_integer = roots.max_safe_integer().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(max_safe_integer.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(max_safe_integer)");
        let max_uint_32 = roots.max_uint_32().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(max_uint_32.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(max_uint_32)");
        let smi_min_value = roots.smi_min_value().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(smi_min_value.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(smi_min_value)");
        let smi_max_value_plus_one = roots.smi_max_value_plus_one().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(smi_max_value_plus_one.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(smi_max_value_plus_one)");
        let self_reference_marker = roots.self_reference_marker().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(self_reference_marker.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(self_reference_marker)");
        let basic_block_counters_marker = roots.basic_block_counters_marker().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(basic_block_counters_marker.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(basic_block_counters_marker)");
        let global_this_binding_scope_info = roots.global_this_binding_scope_info().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(global_this_binding_scope_info.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(global_this_binding_scope_info)");
        let empty_function_scope_info = roots.empty_function_scope_info().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_function_scope_info.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_function_scope_info)");
        let native_scope_info = roots.native_scope_info().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(native_scope_info.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(native_scope_info)");
        let shadow_realm_scope_info = roots.shadow_realm_scope_info().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(shadow_realm_scope_info.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(shadow_realm_scope_info)");
        let empty_symbol_table = roots.empty_symbol_table().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(empty_symbol_table.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(empty_symbol_table)");
        let undefined_context_cell = roots.undefined_context_cell().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(undefined_context_cell.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(undefined_context_cell)");
        let hash_seed = roots.hash_seed().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(hash_seed.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(hash_seed)");
        let preallocated_number_string_table = roots.preallocated_number_string_table().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(preallocated_number_string_table.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(preallocated_number_string_table)");
        let wasm_null = roots.wasm_null().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_null.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_null)");
        let enumerable_string = roots.enumerable_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(enumerable_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(enumerable_string)");
        let configurable_string = roots.configurable_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(configurable_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(configurable_string)");
        let value_string = roots.value_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(value_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(value_string)");
        let writable_string = roots.writable_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(writable_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(writable_string)");
        let adopt_text_string = roots.adopt_text_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(adopt_text_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(adoptText_string)");
        let approximately_sign_string = roots.approximately_sign_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(approximately_sign_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(approximatelySign_string)");
        let base_name_string = roots.base_name_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(base_name_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(baseName_string)");
        let accounting_string = roots.accounting_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(accounting_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(accounting_string)");
        let break_type_string = roots.break_type_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(break_type_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(breakType_string)");
        let calendars_string = roots.calendars_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(calendars_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(calendars_string)");
        let cardinal_string = roots.cardinal_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(cardinal_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(cardinal_string)");
        let case_first_string = roots.case_first_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(case_first_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(caseFirst_string)");
        let ceil_string = roots.ceil_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ceil_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ceil_string)");
        let compare_string = roots.compare_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(compare_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(compare_string)");
        let collation_string = roots.collation_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(collation_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(collation_string)");
        let collations_string = roots.collations_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(collations_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(collations_string)");
        let compact_string = roots.compact_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(compact_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(compact_string)");
        let compact_display_string = roots.compact_display_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(compact_display_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(compactDisplay_string)");
        let currency_string = roots.currency_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(currency_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(currency_string)");
        let currency_display_string = roots.currency_display_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(currency_display_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(currencyDisplay_string)");
        let currency_sign_string = roots.currency_sign_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(currency_sign_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(currencySign_string)");
        let date_style_string = roots.date_style_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(date_style_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dateStyle_string)");
        let date_time_field_string = roots.date_time_field_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(date_time_field_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dateTimeField_string)");
        let day_period_string = roots.day_period_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(day_period_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dayPeriod_string)");
        let days_display_string = roots.days_display_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(days_display_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(daysDisplay_string)");
        let decimal_string = roots.decimal_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(decimal_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(decimal_string)");
        let dialect_string = roots.dialect_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dialect_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dialect_string)");
        let digital_string = roots.digital_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(digital_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(digital_string)");
        let end_range_string = roots.end_range_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(end_range_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(endRange_string)");
        let engineering_string = roots.engineering_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(engineering_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(engineering_string)");
        let except_zero_string = roots.except_zero_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(except_zero_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(exceptZero_string)");
        let expand_string = roots.expand_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(expand_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(expand_string)");
        let exponent_integer_string = roots.exponent_integer_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(exponent_integer_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(exponentInteger_string)");
        let exponent_minus_sign_string = roots.exponent_minus_sign_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(exponent_minus_sign_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(exponentMinusSign_string)");
        let exponent_separator_string = roots.exponent_separator_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(exponent_separator_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(exponentSeparator_string)");
        let fallback_string = roots.fallback_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(fallback_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(fallback_string)");
        let first_string = roots.first_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(first_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(first_string)");
        let first_day_string = roots.first_day_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(first_day_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(firstDay_string)");
        let first_day_of_week_string = roots.first_day_of_week_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(first_day_of_week_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(firstDayOfWeek_string)");
        let floor_string = roots.floor_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(floor_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(floor_string)");
        let format_string = roots.format_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(format_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(format_string)");
        let format_matcher_string = roots.format_matcher_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(format_matcher_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(formatMatcher_string)");
        let fraction_string = roots.fraction_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(fraction_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(fraction_string)");
        let fractional_digits_string = roots.fractional_digits_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(fractional_digits_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(fractionalDigits_string)");
        let fractional_second_string = roots.fractional_second_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(fractional_second_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(fractionalSecond_string)");
        let full_string = roots.full_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(full_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(full_string)");
        let granularity_string = roots.granularity_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(granularity_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(granularity_string)");
        let grapheme_string = roots.grapheme_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(grapheme_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(grapheme_string)");
        let group_string = roots.group_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(group_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(group_string)");
        let h11_string = roots.h11_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(h11_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(h11_string)");
        let h12_string = roots.h12_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(h12_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(h12_string)");
        let h23_string = roots.h23_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(h23_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(h23_string)");
        let h24_string = roots.h24_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(h24_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(h24_string)");
        let half_ceil_string = roots.half_ceil_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(half_ceil_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(halfCeil_string)");
        let half_even_string = roots.half_even_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(half_even_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(halfEven_string)");
        let half_expand_string = roots.half_expand_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(half_expand_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(halfExpand_string)");
        let half_floor_string = roots.half_floor_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(half_floor_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(halfFloor_string)");
        let half_trunc_string = roots.half_trunc_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(half_trunc_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(halfTrunc_string)");
        let hour12_string = roots.hour12_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(hour12_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(hour12_string)");
        let hour_cycle_string = roots.hour_cycle_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(hour_cycle_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(hourCycle_string)");
        let hour_cycles_string = roots.hour_cycles_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(hour_cycles_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(hourCycles_string)");
        let hours_display_string = roots.hours_display_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(hours_display_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(hoursDisplay_string)");
        let ideo_string = roots.ideo_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ideo_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ideo_string)");
        let ignore_punctuation_string = roots.ignore_punctuation_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ignore_punctuation_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ignorePunctuation_string)");
        let invalid_date_string = roots.invalid_date_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(invalid_date_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Invalid_Date_string)");
        let integer_string = roots.integer_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(integer_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(integer_string)");
        let is_word_like_string = roots.is_word_like_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(is_word_like_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(isWordLike_string)");
        let kana_string = roots.kana_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(kana_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(kana_string)");
        let language_string = roots.language_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(language_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(language_string)");
        let language_display_string = roots.language_display_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(language_display_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(languageDisplay_string)");
        let less_precision_string = roots.less_precision_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(less_precision_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(lessPrecision_string)");
        let letter_string = roots.letter_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(letter_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(letter_string)");
        let list_string = roots.list_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(list_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(list_string)");
        let literal_string = roots.literal_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(literal_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(literal_string)");
        let locale_string = roots.locale_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(locale_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(locale_string)");
        let locale_matcher_string = roots.locale_matcher_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(locale_matcher_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(localeMatcher_string)");
        let loose_string = roots.loose_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(loose_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(loose_string)");
        let lower_string = roots.lower_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(lower_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(lower_string)");
        let ltr_string = roots.ltr_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ltr_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ltr_string)");
        let maximum_fraction_digits_string = roots.maximum_fraction_digits_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(maximum_fraction_digits_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(maximumFractionDigits_string)");
        let maximum_significant_digits_string = roots.maximum_significant_digits_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(maximum_significant_digits_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(maximumSignificantDigits_string)");
        let microseconds_display_string = roots.microseconds_display_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(microseconds_display_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(microsecondsDisplay_string)");
        let milliseconds_display_string = roots.milliseconds_display_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(milliseconds_display_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(millisecondsDisplay_string)");
        let min2_string = roots.min2_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(min2_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(min2_string)");
        let minimal_days_string = roots.minimal_days_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(minimal_days_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(minimalDays_string)");
        let minimum_fraction_digits_string = roots.minimum_fraction_digits_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(minimum_fraction_digits_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(minimumFractionDigits_string)");
        let minimum_integer_digits_string = roots.minimum_integer_digits_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(minimum_integer_digits_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(minimumIntegerDigits_string)");
        let minimum_significant_digits_string = roots.minimum_significant_digits_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(minimum_significant_digits_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(minimumSignificantDigits_string)");
        let minus_0 = roots.minus_0().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(minus_0.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(minus_0)");
        let minus_sign_string = roots.minus_sign_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(minus_sign_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(minusSign_string)");
        let minutes_display_string = roots.minutes_display_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(minutes_display_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(minutesDisplay_string)");
        let months_display_string = roots.months_display_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(months_display_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(monthsDisplay_string)");
        let more_precision_string = roots.more_precision_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(more_precision_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(morePrecision_string)");
        let nan_string = roots.nan_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(nan_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(nan_string)");
        let nanoseconds_display_string = roots.nanoseconds_display_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(nanoseconds_display_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(nanosecondsDisplay_string)");
        let narrow_symbol_string = roots.narrow_symbol_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(narrow_symbol_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(narrowSymbol_string)");
        let negative_string = roots.negative_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(negative_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(negative_string)");
        let never_string = roots.never_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(never_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(never_string)");
        let none_string = roots.none_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(none_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(none_string)");
        let notation_string = roots.notation_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(notation_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(notation_string)");
        let normal_string = roots.normal_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(normal_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(normal_string)");
        let numbering_system_string = roots.numbering_system_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(numbering_system_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(numberingSystem_string)");
        let numbering_systems_string = roots.numbering_systems_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(numbering_systems_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(numberingSystems_string)");
        let numeric_string = roots.numeric_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(numeric_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(numeric_string)");
        let ordinal_string = roots.ordinal_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ordinal_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ordinal_string)");
        let percent_sign_string = roots.percent_sign_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(percent_sign_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(percentSign_string)");
        let plus_sign_string = roots.plus_sign_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(plus_sign_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(plusSign_string)");
        let quarter_string = roots.quarter_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(quarter_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(quarter_string)");
        let region_string = roots.region_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(region_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(region_string)");
        let related_year_string = roots.related_year_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(related_year_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(relatedYear_string)");
        let rounding_priority_string = roots.rounding_priority_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(rounding_priority_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(roundingPriority_string)");
        let rtl_string = roots.rtl_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(rtl_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(rtl_string)");
        let scientific_string = roots.scientific_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(scientific_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(scientific_string)");
        let seconds_display_string = roots.seconds_display_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(seconds_display_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(secondsDisplay_string)");
        let segment_string = roots.segment_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(segment_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(segment_string)");
        let segment_iterator_string = roots.segment_iterator_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(segment_iterator_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(SegmentIterator_string)");
        let segments_string = roots.segments_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(segments_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Segments_string)");
        let sensitivity_string = roots.sensitivity_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(sensitivity_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(sensitivity_string)");
        let sep_string = roots.sep_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(sep_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(sep_string)");
        let shared_string = roots.shared_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(shared_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(shared_string)");
        let sign_display_string = roots.sign_display_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(sign_display_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(signDisplay_string)");
        let standard_string = roots.standard_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(standard_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(standard_string)");
        let start_range_string = roots.start_range_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(start_range_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(startRange_string)");
        let strict_string = roots.strict_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(strict_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(strict_string)");
        let strip_if_integer_string = roots.strip_if_integer_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(strip_if_integer_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(stripIfInteger_string)");
        let style_string = roots.style_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(style_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(style_string)");
        let term_string = roots.term_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(term_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(term_string)");
        let text_info_string = roots.text_info_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(text_info_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(textInfo_string)");
        let time_style_string = roots.time_style_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(time_style_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(timeStyle_string)");
        let time_zones_string = roots.time_zones_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(time_zones_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(timeZones_string)");
        let trailing_zero_display_string = roots.trailing_zero_display_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(trailing_zero_display_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(trailingZeroDisplay_string)");
        let trunc_string = roots.trunc_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(trunc_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(trunc_string)");
        let two_digit_string = roots.two_digit_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(two_digit_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(two_digit_string)");
        let type_string = roots.type_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(type_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(type_string)");
        let unknown_string = roots.unknown_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(unknown_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(unknown_string)");
        let upper_string = roots.upper_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(upper_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(upper_string)");
        let usage_string = roots.usage_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(usage_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(usage_string)");
        let use_grouping_string = roots.use_grouping_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(use_grouping_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(useGrouping_string)");
        let unit_display_string = roots.unit_display_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(unit_display_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(unitDisplay_string)");
        let variants_string = roots.variants_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(variants_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(variants_string)");
        let weekday_string = roots.weekday_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(weekday_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(weekday_string)");
        let weekend_string = roots.weekend_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(weekend_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(weekend_string)");
        let weeks_display_string = roots.weeks_display_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(weeks_display_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(weeksDisplay_string)");
        let week_info_string = roots.week_info_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(week_info_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(weekInfo_string)");
        let year_name_string = roots.year_name_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(year_name_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(yearName_string)");
        let years_display_string = roots.years_display_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(years_display_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(yearsDisplay_string)");
        let ascii_nul_string = roots.ascii_nul_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_nul_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_nul_string)");
        let ascii_soh_string = roots.ascii_soh_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_soh_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_soh_string)");
        let ascii_stx_string = roots.ascii_stx_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_stx_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_stx_string)");
        let ascii_etx_string = roots.ascii_etx_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_etx_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_etx_string)");
        let ascii_eot_string = roots.ascii_eot_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_eot_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_eot_string)");
        let ascii_enq_string = roots.ascii_enq_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_enq_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_enq_string)");
        let ascii_ack_string = roots.ascii_ack_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_ack_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_ack_string)");
        let ascii_bel_string = roots.ascii_bel_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_bel_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_bel_string)");
        let ascii_bs_string = roots.ascii_bs_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_bs_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_bs_string)");
        let ascii_ht_string = roots.ascii_ht_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_ht_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_ht_string)");
        let ascii_lf_string = roots.ascii_lf_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_lf_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_lf_string)");
        let ascii_vt_string = roots.ascii_vt_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_vt_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_vt_string)");
        let ascii_ff_string = roots.ascii_ff_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_ff_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_ff_string)");
        let ascii_cr_string = roots.ascii_cr_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_cr_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_cr_string)");
        let ascii_so_string = roots.ascii_so_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_so_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_so_string)");
        let ascii_si_string = roots.ascii_si_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_si_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_si_string)");
        let ascii_dle_string = roots.ascii_dle_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_dle_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_dle_string)");
        let ascii_dc1_string = roots.ascii_dc1_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_dc1_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_dc1_string)");
        let ascii_dc2_string = roots.ascii_dc2_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_dc2_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_dc2_string)");
        let ascii_dc3_string = roots.ascii_dc3_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_dc3_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_dc3_string)");
        let ascii_dc4_string = roots.ascii_dc4_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_dc4_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_dc4_string)");
        let ascii_nak_string = roots.ascii_nak_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_nak_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_nak_string)");
        let ascii_syn_string = roots.ascii_syn_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_syn_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_syn_string)");
        let ascii_etb_string = roots.ascii_etb_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_etb_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_etb_string)");
        let ascii_can_string = roots.ascii_can_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_can_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_can_string)");
        let ascii_em_string = roots.ascii_em_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_em_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_em_string)");
        let ascii_sub_string = roots.ascii_sub_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_sub_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_sub_string)");
        let ascii_esc_string = roots.ascii_esc_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_esc_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_esc_string)");
        let ascii_fs_string = roots.ascii_fs_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_fs_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_fs_string)");
        let ascii_gs_string = roots.ascii_gs_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_gs_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_gs_string)");
        let ascii_rs_string = roots.ascii_rs_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_rs_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_rs_string)");
        let ascii_us_string = roots.ascii_us_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_us_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_us_string)");
        let space_string = roots.space_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(space_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(space_string)");
        let exclamation_mark_string = roots.exclamation_mark_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(exclamation_mark_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(exclamation_mark_string)");
        let double_quotes_string = roots.double_quotes_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(double_quotes_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(double_quotes_string)");
        let hash_string = roots.hash_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(hash_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(hash_string)");
        let dollar_string = roots.dollar_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dollar_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dollar_string)");
        let percent_sign_string_2 = roots.percent_sign_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(percent_sign_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(percent_sign_string)");
        let ampersand_string = roots.ampersand_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ampersand_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ampersand_string)");
        let single_quote_string = roots.single_quote_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(single_quote_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(single_quote_string)");
        let open_parenthesis_string = roots.open_parenthesis_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(open_parenthesis_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(open_parenthesis_string)");
        let close_parenthesis_string = roots.close_parenthesis_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(close_parenthesis_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(close_parenthesis_string)");
        let asterisk_string = roots.asterisk_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(asterisk_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(asterisk_string)");
        let plus_string = roots.plus_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(plus_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(plus_string)");
        let comma_string = roots.comma_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(comma_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(comma_string)");
        let minus_string = roots.minus_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(minus_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(minus_string)");
        let dot_string = roots.dot_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dot_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dot_string)");
        let slash_string = roots.slash_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(slash_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(slash_string)");
        let zero_string = roots.zero_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(zero_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(zero_string)");
        let one_string = roots.one_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(one_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(one_string)");
        let two_string = roots.two_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(two_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(two_string)");
        let three_string = roots.three_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(three_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(three_string)");
        let four_string = roots.four_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(four_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(four_string)");
        let five_string = roots.five_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(five_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(five_string)");
        let six_string = roots.six_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(six_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(six_string)");
        let seven_string = roots.seven_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(seven_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(seven_string)");
        let eight_string = roots.eight_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(eight_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(eight_string)");
        let nine_string = roots.nine_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(nine_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(nine_string)");
        let colon_string = roots.colon_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(colon_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(colon_string)");
        let semicolon_string = roots.semicolon_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(semicolon_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(semicolon_string)");
        let less_than_string = roots.less_than_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(less_than_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(less_than_string)");
        let equals_string = roots.equals_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(equals_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(equals_string)");
        let greater_than_string = roots.greater_than_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(greater_than_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(greater_than_string)");
        let question_mark_string = roots.question_mark_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(question_mark_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(question_mark_string)");
        let at_sign_string = roots.at_sign_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(at_sign_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(at_sign_string)");
        let a_string = roots.a_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(a_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(A_string)");
        let b_string = roots.b_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(b_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(B_string)");
        let c_string = roots.c_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(c_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(C_string)");
        let d_string = roots.d_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(d_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(D_string)");
        let e_string = roots.e_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(e_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(E_string)");
        let f_string = roots.f_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(f_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(F_string)");
        let g_string = roots.g_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(g_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(G_string)");
        let h_string = roots.h_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(h_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(H_string)");
        let i_string = roots.i_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(i_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(I_string)");
        let j_string = roots.j_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(j_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(J_string)");
        let k_string = roots.k_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(k_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(K_string)");
        let l_string = roots.l_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(l_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(L_string)");
        let m_string = roots.m_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(m_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(M_string)");
        let n_string = roots.n_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(n_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(N_string)");
        let o_string = roots.o_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(o_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(O_string)");
        let p_string = roots.p_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(p_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(P_string)");
        let q_string = roots.q_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(q_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Q_string)");
        let r_string = roots.r_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(r_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(R_string)");
        let s_string = roots.s_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(s_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(S_string)");
        let t_string = roots.t_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(t_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(T_string)");
        let u_string = roots.u_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(u_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(U_string)");
        let v_string = roots.v_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(v_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(V_string)");
        let w_string = roots.w_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(w_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(W_string)");
        let x_string = roots.x_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(x_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(X_string)");
        let y_string = roots.y_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(y_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Y_string)");
        let z_string = roots.z_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(z_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Z_string)");
        let open_bracket_string = roots.open_bracket_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(open_bracket_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(open_bracket_string)");
        let backslash_string = roots.backslash_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(backslash_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(backslash_string)");
        let close_bracket_string = roots.close_bracket_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(close_bracket_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(close_bracket_string)");
        let caret_string = roots.caret_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(caret_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(caret_string)");
        let underscore_string = roots.underscore_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(underscore_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(underscore_string)");
        let backtick_string = roots.backtick_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(backtick_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(backtick_string)");
        let a_string_2 = roots.a_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(a_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(a_string)");
        let b_string_2 = roots.b_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(b_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(b_string)");
        let c_string_2 = roots.c_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(c_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(c_string)");
        let d_string_2 = roots.d_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(d_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(d_string)");
        let e_string_2 = roots.e_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(e_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(e_string)");
        let f_string_2 = roots.f_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(f_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(f_string)");
        let g_string_2 = roots.g_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(g_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(g_string)");
        let h_string_2 = roots.h_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(h_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(h_string)");
        let i_string_2 = roots.i_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(i_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(i_string)");
        let j_string_2 = roots.j_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(j_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(j_string)");
        let k_string_2 = roots.k_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(k_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(k_string)");
        let l_string_2 = roots.l_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(l_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(l_string)");
        let m_string_2 = roots.m_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(m_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(m_string)");
        let n_string_2 = roots.n_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(n_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(n_string)");
        let o_string_2 = roots.o_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(o_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(o_string)");
        let p_string_2 = roots.p_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(p_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(p_string)");
        let q_string_2 = roots.q_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(q_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(q_string)");
        let r_string_2 = roots.r_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(r_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(r_string)");
        let s_string_2 = roots.s_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(s_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(s_string)");
        let t_string_2 = roots.t_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(t_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(t_string)");
        let u_string_2 = roots.u_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(u_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(u_string)");
        let v_string_2 = roots.v_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(v_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(v_string)");
        let w_string_2 = roots.w_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(w_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(w_string)");
        let x_string_2 = roots.x_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(x_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(x_string)");
        let y_string_2 = roots.y_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(y_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(y_string)");
        let z_string_2 = roots.z_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(z_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(z_string)");
        let open_brace_string = roots.open_brace_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(open_brace_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(open_brace_string)");
        let pipe_string = roots.pipe_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(pipe_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(pipe_string)");
        let close_brace_string = roots.close_brace_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(close_brace_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(close_brace_string)");
        let tilde_string = roots.tilde_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(tilde_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(tilde_string)");
        let ascii_del_string = roots.ascii_del_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ascii_del_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ascii_del_string)");
        let latin1_80_string = roots.latin1_80_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_80_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_80_string)");
        let latin1_81_string = roots.latin1_81_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_81_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_81_string)");
        let latin1_82_string = roots.latin1_82_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_82_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_82_string)");
        let latin1_83_string = roots.latin1_83_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_83_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_83_string)");
        let latin1_84_string = roots.latin1_84_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_84_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_84_string)");
        let latin1_85_string = roots.latin1_85_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_85_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_85_string)");
        let latin1_86_string = roots.latin1_86_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_86_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_86_string)");
        let latin1_87_string = roots.latin1_87_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_87_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_87_string)");
        let latin1_88_string = roots.latin1_88_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_88_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_88_string)");
        let latin1_89_string = roots.latin1_89_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_89_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_89_string)");
        let latin1_8a_string = roots.latin1_8a_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_8a_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_8a_string)");
        let latin1_8b_string = roots.latin1_8b_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_8b_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_8b_string)");
        let latin1_8c_string = roots.latin1_8c_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_8c_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_8c_string)");
        let latin1_8d_string = roots.latin1_8d_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_8d_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_8d_string)");
        let latin1_8e_string = roots.latin1_8e_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_8e_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_8e_string)");
        let latin1_8f_string = roots.latin1_8f_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_8f_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_8f_string)");
        let latin1_90_string = roots.latin1_90_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_90_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_90_string)");
        let latin1_91_string = roots.latin1_91_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_91_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_91_string)");
        let latin1_92_string = roots.latin1_92_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_92_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_92_string)");
        let latin1_93_string = roots.latin1_93_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_93_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_93_string)");
        let latin1_94_string = roots.latin1_94_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_94_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_94_string)");
        let latin1_95_string = roots.latin1_95_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_95_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_95_string)");
        let latin1_96_string = roots.latin1_96_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_96_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_96_string)");
        let latin1_97_string = roots.latin1_97_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_97_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_97_string)");
        let latin1_98_string = roots.latin1_98_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_98_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_98_string)");
        let latin1_99_string = roots.latin1_99_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_99_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_99_string)");
        let latin1_9a_string = roots.latin1_9a_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_9a_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_9a_string)");
        let latin1_9b_string = roots.latin1_9b_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_9b_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_9b_string)");
        let latin1_9c_string = roots.latin1_9c_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_9c_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_9c_string)");
        let latin1_9d_string = roots.latin1_9d_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_9d_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_9d_string)");
        let latin1_9e_string = roots.latin1_9e_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_9e_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_9e_string)");
        let latin1_9f_string = roots.latin1_9f_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_9f_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_9f_string)");
        let latin1_a0_string = roots.latin1_a0_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_a0_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a0_string)");
        let latin1_a1_string = roots.latin1_a1_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_a1_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a1_string)");
        let latin1_a2_string = roots.latin1_a2_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_a2_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a2_string)");
        let latin1_a3_string = roots.latin1_a3_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_a3_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a3_string)");
        let latin1_a4_string = roots.latin1_a4_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_a4_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a4_string)");
        let latin1_a5_string = roots.latin1_a5_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_a5_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a5_string)");
        let latin1_a6_string = roots.latin1_a6_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_a6_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a6_string)");
        let latin1_a7_string = roots.latin1_a7_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_a7_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a7_string)");
        let latin1_a8_string = roots.latin1_a8_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_a8_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a8_string)");
        let latin1_a9_string = roots.latin1_a9_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_a9_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a9_string)");
        let latin1_aa_string = roots.latin1_aa_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_aa_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_aa_string)");
        let latin1_ab_string = roots.latin1_ab_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_ab_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ab_string)");
        let latin1_ac_string = roots.latin1_ac_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_ac_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ac_string)");
        let latin1_ad_string = roots.latin1_ad_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_ad_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ad_string)");
        let latin1_ae_string = roots.latin1_ae_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_ae_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ae_string)");
        let latin1_af_string = roots.latin1_af_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_af_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_af_string)");
        let latin1_b0_string = roots.latin1_b0_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_b0_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b0_string)");
        let latin1_b1_string = roots.latin1_b1_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_b1_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b1_string)");
        let latin1_b2_string = roots.latin1_b2_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_b2_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b2_string)");
        let latin1_b3_string = roots.latin1_b3_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_b3_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b3_string)");
        let latin1_b4_string = roots.latin1_b4_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_b4_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b4_string)");
        let latin1_b5_string = roots.latin1_b5_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_b5_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b5_string)");
        let latin1_b6_string = roots.latin1_b6_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_b6_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b6_string)");
        let latin1_b7_string = roots.latin1_b7_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_b7_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b7_string)");
        let latin1_b8_string = roots.latin1_b8_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_b8_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b8_string)");
        let latin1_b9_string = roots.latin1_b9_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_b9_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b9_string)");
        let latin1_ba_string = roots.latin1_ba_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_ba_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ba_string)");
        let latin1_bb_string = roots.latin1_bb_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_bb_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_bb_string)");
        let latin1_bc_string = roots.latin1_bc_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_bc_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_bc_string)");
        let latin1_bd_string = roots.latin1_bd_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_bd_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_bd_string)");
        let latin1_be_string = roots.latin1_be_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_be_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_be_string)");
        let latin1_bf_string = roots.latin1_bf_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_bf_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_bf_string)");
        let latin1_c0_string = roots.latin1_c0_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_c0_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c0_string)");
        let latin1_c1_string = roots.latin1_c1_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_c1_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c1_string)");
        let latin1_c2_string = roots.latin1_c2_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_c2_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c2_string)");
        let latin1_c3_string = roots.latin1_c3_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_c3_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c3_string)");
        let latin1_c4_string = roots.latin1_c4_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_c4_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c4_string)");
        let latin1_c5_string = roots.latin1_c5_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_c5_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c5_string)");
        let latin1_c6_string = roots.latin1_c6_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_c6_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c6_string)");
        let latin1_c7_string = roots.latin1_c7_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_c7_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c7_string)");
        let latin1_c8_string = roots.latin1_c8_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_c8_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c8_string)");
        let latin1_c9_string = roots.latin1_c9_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_c9_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c9_string)");
        let latin1_ca_string = roots.latin1_ca_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_ca_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ca_string)");
        let latin1_cb_string = roots.latin1_cb_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_cb_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_cb_string)");
        let latin1_cc_string = roots.latin1_cc_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_cc_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_cc_string)");
        let latin1_cd_string = roots.latin1_cd_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_cd_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_cd_string)");
        let latin1_ce_string = roots.latin1_ce_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_ce_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ce_string)");
        let latin1_cf_string = roots.latin1_cf_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_cf_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_cf_string)");
        let latin1_d0_string = roots.latin1_d0_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_d0_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d0_string)");
        let latin1_d1_string = roots.latin1_d1_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_d1_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d1_string)");
        let latin1_d2_string = roots.latin1_d2_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_d2_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d2_string)");
        let latin1_d3_string = roots.latin1_d3_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_d3_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d3_string)");
        let latin1_d4_string = roots.latin1_d4_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_d4_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d4_string)");
        let latin1_d5_string = roots.latin1_d5_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_d5_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d5_string)");
        let latin1_d6_string = roots.latin1_d6_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_d6_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d6_string)");
        let latin1_d7_string = roots.latin1_d7_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_d7_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d7_string)");
        let latin1_d8_string = roots.latin1_d8_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_d8_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d8_string)");
        let latin1_d9_string = roots.latin1_d9_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_d9_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d9_string)");
        let latin1_da_string = roots.latin1_da_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_da_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_da_string)");
        let latin1_db_string = roots.latin1_db_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_db_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_db_string)");
        let latin1_dc_string = roots.latin1_dc_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_dc_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_dc_string)");
        let latin1_dd_string = roots.latin1_dd_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_dd_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_dd_string)");
        let latin1_de_string = roots.latin1_de_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_de_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_de_string)");
        let latin1_df_string = roots.latin1_df_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_df_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_df_string)");
        let latin1_e0_string = roots.latin1_e0_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_e0_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e0_string)");
        let latin1_e1_string = roots.latin1_e1_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_e1_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e1_string)");
        let latin1_e2_string = roots.latin1_e2_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_e2_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e2_string)");
        let latin1_e3_string = roots.latin1_e3_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_e3_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e3_string)");
        let latin1_e4_string = roots.latin1_e4_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_e4_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e4_string)");
        let latin1_e5_string = roots.latin1_e5_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_e5_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e5_string)");
        let latin1_e6_string = roots.latin1_e6_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_e6_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e6_string)");
        let latin1_e7_string = roots.latin1_e7_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_e7_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e7_string)");
        let latin1_e8_string = roots.latin1_e8_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_e8_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e8_string)");
        let latin1_e9_string = roots.latin1_e9_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_e9_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e9_string)");
        let latin1_ea_string = roots.latin1_ea_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_ea_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ea_string)");
        let latin1_eb_string = roots.latin1_eb_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_eb_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_eb_string)");
        let latin1_ec_string = roots.latin1_ec_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_ec_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ec_string)");
        let latin1_ed_string = roots.latin1_ed_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_ed_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ed_string)");
        let latin1_ee_string = roots.latin1_ee_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_ee_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ee_string)");
        let latin1_ef_string = roots.latin1_ef_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_ef_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ef_string)");
        let latin1_f0_string = roots.latin1_f0_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_f0_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f0_string)");
        let latin1_f1_string = roots.latin1_f1_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_f1_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f1_string)");
        let latin1_f2_string = roots.latin1_f2_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_f2_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f2_string)");
        let latin1_f3_string = roots.latin1_f3_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_f3_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f3_string)");
        let latin1_f4_string = roots.latin1_f4_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_f4_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f4_string)");
        let latin1_f5_string = roots.latin1_f5_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_f5_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f5_string)");
        let latin1_f6_string = roots.latin1_f6_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_f6_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f6_string)");
        let latin1_f7_string = roots.latin1_f7_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_f7_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f7_string)");
        let latin1_f8_string = roots.latin1_f8_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_f8_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f8_string)");
        let latin1_f9_string = roots.latin1_f9_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_f9_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f9_string)");
        let latin1_fa_string = roots.latin1_fa_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_fa_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_fa_string)");
        let latin1_fb_string = roots.latin1_fb_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_fb_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_fb_string)");
        let latin1_fc_string = roots.latin1_fc_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_fc_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_fc_string)");
        let latin1_fd_string = roots.latin1_fd_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_fd_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_fd_string)");
        let latin1_fe_string = roots.latin1_fe_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_fe_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_fe_string)");
        let latin1_ff_string = roots.latin1_ff_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(latin1_ff_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ff_string)");
        let add_string = roots.add_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(add_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(add_string)");
        let aggregate_error_string = roots.aggregate_error_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(aggregate_error_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(AggregateError_string)");
        let alphabet_string = roots.alphabet_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(alphabet_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(alphabet_string)");
        let always_string = roots.always_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(always_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(always_string)");
        let anonymous_string = roots.anonymous_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(anonymous_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(anonymous_string)");
        let apply_string = roots.apply_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(apply_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(apply_string)");
        let arguments_string = roots.arguments_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(arguments_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Arguments_string)");
        let arguments_string_2 = roots.arguments_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(arguments_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(arguments_string)");
        let arguments_to_string = roots.arguments_to_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(arguments_to_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(arguments_to_string)");
        let array_string = roots.array_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(array_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Array_string)");
        let array_to_string = roots.array_to_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(array_to_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(array_to_string)");
        let array_buffer_string = roots.array_buffer_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(array_buffer_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ArrayBuffer_string)");
        let array_iterator_string = roots.array_iterator_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(array_iterator_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ArrayIterator_string)");
        let as_string = roots.as_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(as_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(as_string)");
        let assert_string = roots.assert_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(assert_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(assert_string)");
        let async_string = roots.async_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(async_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(async_string)");
        let auto_string = roots.auto_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(auto_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(auto_string)");
        let bigint64_array_string = roots.bigint64_array_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(bigint64_array_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(BigInt64Array_string)");
        let bigint_string = roots.bigint_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(bigint_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(BigInt_string)");
        let bigint_string_2 = roots.bigint_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(bigint_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(bigint_string)");
        let big_uint64_array_string = roots.big_uint64_array_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(big_uint64_array_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(BigUint64Array_string)");
        let bind_string = roots.bind_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(bind_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(bind_string)");
        let blank_string = roots.blank_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(blank_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(blank_string)");
        let boolean_string = roots.boolean_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(boolean_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Boolean_string)");
        let boolean_string_2 = roots.boolean_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(boolean_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(boolean_string)");
        let boolean_to_string = roots.boolean_to_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(boolean_to_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(boolean_to_string)");
        let bound__string = roots.bound__string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(bound__string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(bound__string)");
        let buffer_string = roots.buffer_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(buffer_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(buffer_string)");
        let byte_length_string = roots.byte_length_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(byte_length_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(byte_length_string)");
        let byte_offset_string = roots.byte_offset_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(byte_offset_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(byte_offset_string)");
        let calendar_string = roots.calendar_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(calendar_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(calendar_string)");
        let calendar_id_string = roots.calendar_id_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(calendar_id_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(calendarId_string)");
        let calendar_name_string = roots.calendar_name_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(calendar_name_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(calendarName_string)");
        let callee_string = roots.callee_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(callee_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(callee_string)");
        let caller_string = roots.caller_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(caller_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(caller_string)");
        let cause_string = roots.cause_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(cause_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(cause_string)");
        let character_string = roots.character_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(character_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(character_string)");
        let code_string = roots.code_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(code_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(code_string)");
        let column_string = roots.column_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(column_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(column_string)");
        let compile_error_string = roots.compile_error_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(compile_error_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(CompileError_string)");
        let computed_string = roots.computed_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(computed_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(computed_string)");
        let conjunction_string = roots.conjunction_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(conjunction_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(conjunction_string)");
        let console_string = roots.console_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(console_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(console_string)");
        let constrain_string = roots.constrain_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(constrain_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(constrain_string)");
        let construct_string = roots.construct_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(construct_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(construct_string)");
        let current_string = roots.current_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(current_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(current_string)");
        let date_string = roots.date_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(date_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Date_string)");
        let date_to_string = roots.date_to_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(date_to_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(date_to_string)");
        let date_add_string = roots.date_add_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(date_add_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dateAdd_string)");
        let date_from_fields_string = roots.date_from_fields_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(date_from_fields_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dateFromFields_string)");
        let date_until_string = roots.date_until_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(date_until_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dateUntil_string)");
        let day_string = roots.day_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(day_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(day_string)");
        let day_of_week_string = roots.day_of_week_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(day_of_week_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dayOfWeek_string)");
        let day_of_year_string = roots.day_of_year_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(day_of_year_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dayOfYear_string)");
        let days_string = roots.days_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(days_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(days_string)");
        let days_in_month_string = roots.days_in_month_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(days_in_month_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(daysInMonth_string)");
        let days_in_week_string = roots.days_in_week_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(days_in_week_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(daysInWeek_string)");
        let days_in_year_string = roots.days_in_year_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(days_in_year_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(daysInYear_string)");
        let default_string = roots.default_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(default_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(default_string)");
        let defer_string = roots.defer_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(defer_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(defer_string)");
        let deferred_module_string = roots.deferred_module_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(deferred_module_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Deferred_Module_string)");
        let define_property_string = roots.define_property_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(define_property_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(defineProperty_string)");
        let delete_property_string = roots.delete_property_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(delete_property_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(deleteProperty_string)");
        let detached_string = roots.detached_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(detached_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(detached_string)");
        let direction_string = roots.direction_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(direction_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(direction_string)");
        let disambiguation_string = roots.disambiguation_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(disambiguation_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(disambiguation_string)");
        let disjunction_string = roots.disjunction_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(disjunction_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(disjunction_string)");
        let disposed_string = roots.disposed_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(disposed_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(disposed_string)");
        let done_string = roots.done_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(done_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(done_string)");
        let dot_brand_string = roots.dot_brand_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dot_brand_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dot_brand_string)");
        let dot_catch_string = roots.dot_catch_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dot_catch_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dot_catch_string)");
        let dot_default_string = roots.dot_default_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dot_default_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dot_default_string)");
        let dot_for_string = roots.dot_for_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dot_for_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dot_for_string)");
        let dot_generator_object_string = roots.dot_generator_object_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dot_generator_object_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dot_generator_object_string)");
        let dot_home_object_string = roots.dot_home_object_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dot_home_object_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dot_home_object_string)");
        let dot_new_target_string = roots.dot_new_target_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dot_new_target_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dot_new_target_string)");
        let dot_repl_result_string = roots.dot_repl_result_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dot_repl_result_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dot_repl_result_string)");
        let dot_result_string = roots.dot_result_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dot_result_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dot_result_string)");
        let dot_static_home_object_string = roots.dot_static_home_object_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dot_static_home_object_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dot_static_home_object_string)");
        let dot_switch_tag_string = roots.dot_switch_tag_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dot_switch_tag_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dot_switch_tag_string)");
        let dot_this_function_string = roots.dot_this_function_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dot_this_function_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dot_this_function_string)");
        let dot_all_string = roots.dot_all_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dot_all_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dotAll_string)");
        let element_string = roots.element_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(element_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(element_string)");
        let epoch_milliseconds_string = roots.epoch_milliseconds_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(epoch_milliseconds_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(epochMilliseconds_string)");
        let epoch_nanoseconds_string = roots.epoch_nanoseconds_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(epoch_nanoseconds_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(epochNanoseconds_string)");
        let era_string = roots.era_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(era_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(era_string)");
        let era_year_string = roots.era_year_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(era_year_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(eraYear_string)");
        let error_string = roots.error_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(error_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Error_string)");
        let error_string_2 = roots.error_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(error_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(error_string)");
        let error_to_string = roots.error_to_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(error_to_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(error_to_string)");
        let errors_string = roots.errors_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(errors_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(errors_string)");
        let eval_string = roots.eval_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(eval_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(eval_string)");
        let eval_error_string = roots.eval_error_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(eval_error_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(EvalError_string)");
        let exception_string = roots.exception_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(exception_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(exception_string)");
        let exec_string = roots.exec_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(exec_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(exec_string)");
        let false_string = roots.false_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(false_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(false_string)");
        let fields_string = roots.fields_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(fields_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(fields_string)");
        let finalization_registry_string = roots.finalization_registry_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(finalization_registry_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(FinalizationRegistry_string)");
        let flags_string = roots.flags_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(flags_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(flags_string)");
        let float16_array_string = roots.float16_array_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(float16_array_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Float16Array_string)");
        let float32_array_string = roots.float32_array_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(float32_array_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Float32Array_string)");
        let float64_array_string = roots.float64_array_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(float64_array_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Float64Array_string)");
        let fractional_second_digits_string = roots.fractional_second_digits_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(fractional_second_digits_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(fractionalSecondDigits_string)");
        let from_string = roots.from_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(from_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(from_string)");
        let function_native_code_string = roots.function_native_code_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(function_native_code_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(function_native_code_string)");
        let function_prototype_apply_string = roots.function_prototype_apply_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(function_prototype_apply_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Function_prototype_apply_string)");
        let function_prototype_call_string = roots.function_prototype_call_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(function_prototype_call_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Function_prototype_call_string)");
        let function_string = roots.function_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(function_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Function_string)");
        let function_string_2 = roots.function_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(function_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(function_string)");
        let function_to_string = roots.function_to_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(function_to_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(function_to_string)");
        let generator_string = roots.generator_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(generator_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Generator_string)");
        let get_space_string = roots.get_space_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(get_space_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(get_space_string)");
        let get_string = roots.get_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(get_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(get_string)");
        let get_offset_nanoseconds_for_string = roots.get_offset_nanoseconds_for_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(get_offset_nanoseconds_for_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(getOffsetNanosecondsFor_string)");
        let get_own_property_descriptor_string = roots.get_own_property_descriptor_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(get_own_property_descriptor_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(getOwnPropertyDescriptor_string)");
        let get_possible_instants_for_string = roots.get_possible_instants_for_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(get_possible_instants_for_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(getPossibleInstantsFor_string)");
        let get_prototype_of_string = roots.get_prototype_of_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(get_prototype_of_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(getPrototypeOf_string)");
        let get_time_zone_transition_string = roots.get_time_zone_transition_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(get_time_zone_transition_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(getTimeZoneTransition_string)");
        let global_string = roots.global_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(global_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(global_string)");
        let global_this_string = roots.global_this_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(global_this_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(globalThis_string)");
        let groups_string = roots.groups_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(groups_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(groups_string)");
        let growable_string = roots.growable_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(growable_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(growable_string)");
        let has_string = roots.has_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(has_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(has_string)");
        let has_indices_string = roots.has_indices_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(has_indices_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(hasIndices_string)");
        let hour_string = roots.hour_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(hour_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(hour_string)");
        let hours_string = roots.hours_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(hours_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(hours_string)");
        let hours_in_day_string = roots.hours_in_day_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(hours_in_day_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(hoursInDay_string)");
        let id_string = roots.id_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(id_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(id_string)");
        let ignore_case_string = roots.ignore_case_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ignore_case_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ignoreCase_string)");
        let illegal_access_string = roots.illegal_access_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(illegal_access_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(illegal_access_string)");
        let illegal_argument_string = roots.illegal_argument_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(illegal_argument_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(illegal_argument_string)");
        let immutable_string = roots.immutable_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(immutable_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(immutable_string)");
        let index_string = roots.index_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(index_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(index_string)");
        let indices_string = roots.indices_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(indices_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(indices_string)");
        let infinity_string = roots.infinity_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(infinity_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Infinity_string)");
        let infinity_string_2 = roots.infinity_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(infinity_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(infinity_string)");
        let in_leap_year_string = roots.in_leap_year_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(in_leap_year_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(inLeapYear_string)");
        let input_string = roots.input_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(input_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(input_string)");
        let instance_members_initializer_string = roots.instance_members_initializer_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(instance_members_initializer_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(instance_members_initializer_string)");
        let int16_array_string = roots.int16_array_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(int16_array_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Int16Array_string)");
        let int32_array_string = roots.int32_array_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(int32_array_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Int32Array_string)");
        let int8_array_string = roots.int8_array_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(int8_array_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Int8Array_string)");
        let is_extensible_string = roots.is_extensible_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(is_extensible_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(isExtensible_string)");
        let iso8601_string = roots.iso8601_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(iso8601_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(iso8601_string)");
        let iso_day_string = roots.iso_day_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(iso_day_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(isoDay_string)");
        let iso_hour_string = roots.iso_hour_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(iso_hour_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(isoHour_string)");
        let iso_microsecond_string = roots.iso_microsecond_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(iso_microsecond_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(isoMicrosecond_string)");
        let iso_millisecond_string = roots.iso_millisecond_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(iso_millisecond_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(isoMillisecond_string)");
        let iso_minute_string = roots.iso_minute_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(iso_minute_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(isoMinute_string)");
        let iso_month_string = roots.iso_month_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(iso_month_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(isoMonth_string)");
        let iso_nanosecond_string = roots.iso_nanosecond_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(iso_nanosecond_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(isoNanosecond_string)");
        let iso_second_string = roots.iso_second_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(iso_second_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(isoSecond_string)");
        let iso_year_string = roots.iso_year_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(iso_year_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(isoYear_string)");
        let iterator_string = roots.iterator_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(iterator_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Iterator_string)");
        let js_memory_estimate_string = roots.js_memory_estimate_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(js_memory_estimate_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(jsMemoryEstimate_string)");
        let js_memory_range_string = roots.js_memory_range_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(js_memory_range_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(jsMemoryRange_string)");
        let keys_string = roots.keys_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(keys_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(keys_string)");
        let largest_unit_string = roots.largest_unit_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(largest_unit_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(largestUnit_string)");
        let last_chunk_handling_string = roots.last_chunk_handling_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(last_chunk_handling_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(last_chunk_handling_string)");
        let last_index_string = roots.last_index_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(last_index_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(lastIndex_string)");
        let let_string = roots.let_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(let_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(let_string)");
        let line_string = roots.line_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(line_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(line_string)");
        let linear_string = roots.linear_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(linear_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(linear_string)");
        let link_error_string = roots.link_error_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(link_error_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(LinkError_string)");
        let long_string = roots.long_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(long_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(long_string)");
        let map_string = roots.map_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(map_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Map_string)");
        let map_iterator_string = roots.map_iterator_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(map_iterator_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(MapIterator_string)");
        let max_byte_length_string = roots.max_byte_length_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(max_byte_length_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(max_byte_length_string)");
        let medium_string = roots.medium_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(medium_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(medium_string)");
        let merge_fields_string = roots.merge_fields_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(merge_fields_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(mergeFields_string)");
        let message_string = roots.message_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(message_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(message_string)");
        let meta_string = roots.meta_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(meta_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(meta_string)");
        let microsecond_string = roots.microsecond_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(microsecond_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(microsecond_string)");
        let microseconds_string = roots.microseconds_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(microseconds_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(microseconds_string)");
        let millisecond_string = roots.millisecond_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(millisecond_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(millisecond_string)");
        let milliseconds_string = roots.milliseconds_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(milliseconds_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(milliseconds_string)");
        let minus_infinity_string = roots.minus_infinity_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(minus_infinity_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(minus_Infinity_string)");
        let minute_string = roots.minute_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(minute_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(minute_string)");
        let minutes_string = roots.minutes_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(minutes_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(minutes_string)");
        let module_string = roots.module_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(module_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Module_string)");
        let month_string = roots.month_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(month_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(month_string)");
        let month_code_string = roots.month_code_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(month_code_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(monthCode_string)");
        let month_day_from_fields_string = roots.month_day_from_fields_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(month_day_from_fields_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(monthDayFromFields_string)");
        let months_string = roots.months_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(months_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(months_string)");
        let months_in_year_string = roots.months_in_year_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(months_in_year_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(monthsInYear_string)");
        let multiline_string = roots.multiline_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(multiline_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(multiline_string)");
        let nan_string_2 = roots.nan_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(nan_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(NaN_string)");
        let nanosecond_string = roots.nanosecond_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(nanosecond_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(nanosecond_string)");
        let nanoseconds_string = roots.nanoseconds_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(nanoseconds_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(nanoseconds_string)");
        let narrow_string = roots.narrow_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(narrow_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(narrow_string)");
        let native_string = roots.native_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(native_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(native_string)");
        let nfc_string = roots.nfc_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(nfc_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(NFC_string)");
        let nfd_string = roots.nfd_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(nfd_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(NFD_string)");
        let nfkc_string = roots.nfkc_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(nfkc_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(NFKC_string)");
        let nfkd_string = roots.nfkd_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(nfkd_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(NFKD_string)");
        let not_equal_string = roots.not_equal_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(not_equal_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(not_equal_string)");
        let null_string = roots.null_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(null_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(null_string)");
        let null_to_string = roots.null_to_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(null_to_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(null_to_string)");
        let number_string = roots.number_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(number_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Number_string)");
        let number_string_2 = roots.number_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(number_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(number_string)");
        let number_to_string = roots.number_to_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(number_to_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(number_to_string)");
        let object_prototype_string = roots.object_prototype_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(object_prototype_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Object_prototype_string)");
        let object_string = roots.object_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(object_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Object_string)");
        let object_string_2 = roots.object_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(object_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(object_string)");
        let object_to_string = roots.object_to_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(object_to_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(object_to_string)");
        let offset_string = roots.offset_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(offset_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(offset_string)");
        let offset_nanoseconds_string = roots.offset_nanoseconds_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(offset_nanoseconds_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(offsetNanoseconds_string)");
        let ok_string = roots.ok_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(ok_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ok_string)");
        let other_string = roots.other_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(other_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(other_string)");
        let overflow_string = roots.overflow_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(overflow_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(overflow_string)");
        let own_keys_string = roots.own_keys_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(own_keys_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ownKeys_string)");
        let percent_string = roots.percent_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(percent_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(percent_string)");
        let plain_date_string = roots.plain_date_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(plain_date_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(plainDate_string)");
        let plain_time_string = roots.plain_time_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(plain_time_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(plainTime_string)");
        let position_string = roots.position_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(position_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(position_string)");
        let prevent_extensions_string = roots.prevent_extensions_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(prevent_extensions_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(preventExtensions_string)");
        let private_constructor_string = roots.private_constructor_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(private_constructor_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(private_constructor_string)");
        let promise_string = roots.promise_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(promise_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Promise_string)");
        let promise_string_2 = roots.promise_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(promise_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(promise_string)");
        let proto_string = roots.proto_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(proto_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(proto_string)");
        let proxy_string = roots.proxy_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(proxy_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(proxy_string)");
        let proxy_string_2 = roots.proxy_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(proxy_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Proxy_string)");
        let query_colon_string = roots.query_colon_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(query_colon_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(query_colon_string)");
        let range_error_string = roots.range_error_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(range_error_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(RangeError_string)");
        let raw_json_string = roots.raw_json_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(raw_json_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(raw_json_string)");
        let raw_string = roots.raw_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(raw_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(raw_string)");
        let read_string = roots.read_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(read_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(read_string)");
        let reference_error_string = roots.reference_error_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(reference_error_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ReferenceError_string)");
        let reflect_get_string = roots.reflect_get_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(reflect_get_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ReflectGet_string)");
        let reflect_has_string = roots.reflect_has_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(reflect_has_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ReflectHas_string)");
        let regexp_string = roots.regexp_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(regexp_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(RegExp_string)");
        let regexp_to_string = roots.regexp_to_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(regexp_to_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(regexp_to_string)");
        let reject_string = roots.reject_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(reject_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(reject_string)");
        let relative_to_string = roots.relative_to_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(relative_to_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(relativeTo_string)");
        let resizable_string = roots.resizable_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(resizable_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(resizable_string)");
        let resizable_array_buffer_string = roots.resizable_array_buffer_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(resizable_array_buffer_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ResizableArrayBuffer_string)");
        let return_string = roots.return_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(return_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(return_string)");
        let revoke_string = roots.revoke_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(revoke_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(revoke_string)");
        let rounding_increment_string = roots.rounding_increment_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(rounding_increment_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(roundingIncrement_string)");
        let rounding_mode_string = roots.rounding_mode_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(rounding_mode_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(roundingMode_string)");
        let runtime_error_string = roots.runtime_error_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(runtime_error_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(RuntimeError_string)");
        let script_string = roots.script_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(script_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Script_string)");
        let script_string_2 = roots.script_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(script_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(script_string)");
        let second_string = roots.second_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(second_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(second_string)");
        let seconds_string = roots.seconds_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(seconds_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(seconds_string)");
        let sentence_string = roots.sentence_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(sentence_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(sentence_string)");
        let set_space_string = roots.set_space_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(set_space_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(set_space_string)");
        let set_string = roots.set_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(set_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Set_string)");
        let set_string_2 = roots.set_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(set_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(set_string)");
        let set_iterator_string = roots.set_iterator_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(set_iterator_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(SetIterator_string)");
        let set_prototype_of_string = roots.set_prototype_of_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(set_prototype_of_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(setPrototypeOf_string)");
        let shadow_realm_string = roots.shadow_realm_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(shadow_realm_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(ShadowRealm_string)");
        let shared_array_buffer_string = roots.shared_array_buffer_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(shared_array_buffer_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(SharedArrayBuffer_string)");
        let short_string = roots.short_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(short_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(short_string)");
        let sign_string = roots.sign_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(sign_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(sign_string)");
        let size_string = roots.size_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(size_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(size_string)");
        let smallest_unit_string = roots.smallest_unit_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(smallest_unit_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(smallestUnit_string)");
        let source_string = roots.source_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(source_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(source_string)");
        let source_text_string = roots.source_text_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(source_text_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(sourceText_string)");
        let stack_string = roots.stack_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(stack_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(stack_string)");
        let stack_trace_limit_string = roots.stack_trace_limit_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(stack_trace_limit_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(stackTraceLimit_string)");
        let static_initializer_string = roots.static_initializer_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(static_initializer_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(static_initializer_string)");
        let sticky_string = roots.sticky_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(sticky_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(sticky_string)");
        let string_string = roots.string_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(string_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(String_string)");
        let string_string_2 = roots.string_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(string_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(string_string)");
        let string_to_string = roots.string_to_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(string_to_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(string_to_string)");
        let suppressed_string = roots.suppressed_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(suppressed_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(suppressed_string)");
        let suppressed_error_string = roots.suppressed_error_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(suppressed_error_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(SuppressedError_string)");
        let suspend_error_string = roots.suspend_error_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(suspend_error_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(SuspendError_string)");
        let symbol_iterator_string = roots.symbol_iterator_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(symbol_iterator_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Symbol_iterator_string)");
        let symbol_match_all_string = roots.symbol_match_all_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(symbol_match_all_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Symbol_match_all_string)");
        let symbol_replace_string = roots.symbol_replace_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(symbol_replace_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Symbol_replace_string)");
        let symbol_species_string = roots.symbol_species_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(symbol_species_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(symbol_species_string)");
        let symbol_species_string_2 = roots.symbol_species_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(symbol_species_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Symbol_species_string)");
        let symbol_split_string = roots.symbol_split_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(symbol_split_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Symbol_split_string)");
        let symbol_string = roots.symbol_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(symbol_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Symbol_string)");
        let symbol_string_2 = roots.symbol_string_2().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(symbol_string_2.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(symbol_string)");
        let syntax_error_string = roots.syntax_error_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(syntax_error_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(SyntaxError_string)");
        let target_string = roots.target_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(target_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(target_string)");
        let this_string = roots.this_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(this_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(this_string)");
        let throw_string = roots.throw_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(throw_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(throw_string)");
        let timed_out_string = roots.timed_out_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(timed_out_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(timed_out_string)");
        let time_zone_string = roots.time_zone_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(time_zone_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(timeZone_string)");
        let time_zone_id_string = roots.time_zone_id_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(time_zone_id_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(timeZoneId_string)");
        let time_zone_name_string = roots.time_zone_name_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(time_zone_name_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(timeZoneName_string)");
        let to_json_string = roots.to_json_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(to_json_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(toJSON_string)");
        let to_string_string = roots.to_string_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(to_string_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(toString_string)");
        let total_string = roots.total_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(total_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(total_string)");
        let true_string = roots.true_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(true_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(true_string)");
        let typed_array_length_string = roots.typed_array_length_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(typed_array_length_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(TypedArrayLength_string)");
        let type_error_string = roots.type_error_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(type_error_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(TypeError_string)");
        let uint16_array_string = roots.uint16_array_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(uint16_array_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Uint16Array_string)");
        let uint32_array_string = roots.uint32_array_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(uint32_array_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Uint32Array_string)");
        let uint8_array_string = roots.uint8_array_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(uint8_array_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Uint8Array_string)");
        let uint8_clamped_array_string = roots.uint8_clamped_array_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(uint8_clamped_array_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(Uint8ClampedArray_string)");
        let undefined_string = roots.undefined_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(undefined_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(undefined_string)");
        let undefined_to_string = roots.undefined_to_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(undefined_to_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(undefined_to_string)");
        let unicode_string = roots.unicode_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(unicode_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(unicode_string)");
        let unicode_sets_string = roots.unicode_sets_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(unicode_sets_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(unicodeSets_string)");
        let unit_string = roots.unit_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(unit_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(unit_string)");
        let uri_error_string = roots.uri_error_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(uri_error_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(URIError_string)");
        let utc_string = roots.utc_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(utc_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(UTC_string)");
        let weak_map_string = roots.weak_map_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(weak_map_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(WeakMap_string)");
        let weak_ref_string = roots.weak_ref_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(weak_ref_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(WeakRef_string)");
        let weak_set_string = roots.weak_set_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(weak_set_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(WeakSet_string)");
        let web_assembly_exception_string = roots.web_assembly_exception_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(web_assembly_exception_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(WebAssemblyException_string)");
        let web_assembly_module_string = roots.web_assembly_module_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(web_assembly_module_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(WebAssemblyModule_string)");
        let week_string = roots.week_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(week_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(week_string)");
        let week_of_year_string = roots.week_of_year_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(week_of_year_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(weekOfYear_string)");
        let weeks_string = roots.weeks_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(weeks_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(weeks_string)");
        let with_string = roots.with_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(with_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(with_string)");
        let word_string = roots.word_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(word_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(word_string)");
        let written_string = roots.written_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(written_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(written_string)");
        let year_string = roots.year_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(year_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(year_string)");
        let year_month_from_fields_string = roots.year_month_from_fields_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(year_month_from_fields_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(yearMonthFromFields_string)");
        let year_of_week_string = roots.year_of_week_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(year_of_week_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(yearOfWeek_string)");
        let years_string = roots.years_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(years_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(years_string)");
        let not_mapped_symbol = roots.not_mapped_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(not_mapped_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(not_mapped_symbol)");
        let uninitialized_symbol = roots.uninitialized_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(uninitialized_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(uninitialized_symbol)");
        let megamorphic_symbol = roots.megamorphic_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(megamorphic_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(megamorphic_symbol)");
        let elements_transition_symbol = roots.elements_transition_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(elements_transition_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(elements_transition_symbol)");
        let mega_dom_symbol = roots.mega_dom_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(mega_dom_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(mega_dom_symbol)");
        let array_buffer_wasm_memory_symbol = roots.array_buffer_wasm_memory_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(array_buffer_wasm_memory_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(array_buffer_wasm_memory_symbol)");
        let call_site_info_symbol = roots.call_site_info_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(call_site_info_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(call_site_info_symbol)");
        let class_fields_symbol = roots.class_fields_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(class_fields_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(class_fields_symbol)");
        let class_positions_symbol = roots.class_positions_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(class_positions_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(class_positions_symbol)");
        let detached_symbol = roots.detached_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(detached_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(detached_symbol)");
        let error_end_pos_symbol = roots.error_end_pos_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(error_end_pos_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(error_end_pos_symbol)");
        let error_message_symbol = roots.error_message_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(error_message_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(error_message_symbol)");
        let error_script_symbol = roots.error_script_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(error_script_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(error_script_symbol)");
        let error_stack_symbol = roots.error_stack_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(error_stack_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(error_stack_symbol)");
        let error_start_pos_symbol = roots.error_start_pos_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(error_start_pos_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(error_start_pos_symbol)");
        let frozen_symbol = roots.frozen_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(frozen_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(frozen_symbol)");
        let interpreter_trampoline_symbol = roots.interpreter_trampoline_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(interpreter_trampoline_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(interpreter_trampoline_symbol)");
        let native_context_index_symbol = roots.native_context_index_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(native_context_index_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(native_context_index_symbol)");
        let nonextensible_symbol = roots.nonextensible_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(nonextensible_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(nonextensible_symbol)");
        let promise_debug_message_symbol = roots.promise_debug_message_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(promise_debug_message_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(promise_debug_message_symbol)");
        let promise_forwarding_handler_symbol = roots.promise_forwarding_handler_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(promise_forwarding_handler_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(promise_forwarding_handler_symbol)");
        let promise_handled_by_symbol = roots.promise_handled_by_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(promise_handled_by_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(promise_handled_by_symbol)");
        let promise_awaited_by_symbol = roots.promise_awaited_by_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(promise_awaited_by_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(promise_awaited_by_symbol)");
        let regexp_result_regexp_input_symbol = roots.regexp_result_regexp_input_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(regexp_result_regexp_input_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(regexp_result_regexp_input_symbol)");
        let regexp_result_regexp_last_index_symbol = roots.regexp_result_regexp_last_index_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(regexp_result_regexp_last_index_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(regexp_result_regexp_last_index_symbol)");
        let sealed_symbol = roots.sealed_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(sealed_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(sealed_symbol)");
        let template_literal_function_literal_id_symbol = roots.template_literal_function_literal_id_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(template_literal_function_literal_id_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(template_literal_function_literal_id_symbol)");
        let template_literal_slot_id_symbol = roots.template_literal_slot_id_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(template_literal_slot_id_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(template_literal_slot_id_symbol)");
        let wasm_cross_instance_call_symbol = roots.wasm_cross_instance_call_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_cross_instance_call_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_cross_instance_call_symbol)");
        let wasm_exception_tag_symbol = roots.wasm_exception_tag_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_exception_tag_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_exception_tag_symbol)");
        let wasm_exception_values_symbol = roots.wasm_exception_values_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_exception_values_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_exception_values_symbol)");
        let wasm_uncatchable_symbol = roots.wasm_uncatchable_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_uncatchable_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_uncatchable_symbol)");
        let wasm_debug_proxy_cache_symbol = roots.wasm_debug_proxy_cache_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_debug_proxy_cache_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_debug_proxy_cache_symbol)");
        let wasm_debug_proxy_names_symbol = roots.wasm_debug_proxy_names_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_debug_proxy_names_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_debug_proxy_names_symbol)");
        let async_iterator_symbol = roots.async_iterator_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(async_iterator_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(async_iterator_symbol)");
        let intl_fallback_symbol = roots.intl_fallback_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(intl_fallback_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(intl_fallback_symbol)");
        let match_symbol = roots.match_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(match_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(match_symbol)");
        let search_symbol = roots.search_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(search_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(search_symbol)");
        let unscopables_symbol = roots.unscopables_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(unscopables_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(unscopables_symbol)");
        let dispose_symbol = roots.dispose_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(dispose_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(dispose_symbol)");
        let async_dispose_symbol = roots.async_dispose_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(async_dispose_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(async_dispose_symbol)");
        let has_instance_symbol = roots.has_instance_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(has_instance_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(has_instance_symbol)");
        let to_string_tag_symbol = roots.to_string_tag_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(to_string_tag_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(to_string_tag_symbol)");
        let promise_fulfill_reaction_job_task_map = roots.promise_fulfill_reaction_job_task_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(promise_fulfill_reaction_job_task_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(promise_fulfill_reaction_job_task_map)");
        let promise_reject_reaction_job_task_map = roots.promise_reject_reaction_job_task_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(promise_reject_reaction_job_task_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(promise_reject_reaction_job_task_map)");
        let async_resume_task_map = roots.async_resume_task_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(async_resume_task_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(async_resume_task_map)");
        let callable_task_map = roots.callable_task_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(callable_task_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(callable_task_map)");
        let callback_task_map = roots.callback_task_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(callback_task_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(callback_task_map)");
        let promise_resolve_thenable_job_task_map = roots.promise_resolve_thenable_job_task_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(promise_resolve_thenable_job_task_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(promise_resolve_thenable_job_task_map)");
        let access_check_info_map = roots.access_check_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(access_check_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(access_check_info_map)");
        let accessor_pair_map = roots.accessor_pair_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(accessor_pair_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(accessor_pair_map)");
        let aliased_arguments_entry_map = roots.aliased_arguments_entry_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(aliased_arguments_entry_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(aliased_arguments_entry_map)");
        let array_boilerplate_description_map = roots.array_boilerplate_description_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(array_boilerplate_description_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(array_boilerplate_description_map)");
        let async_generator_request_map = roots.async_generator_request_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(async_generator_request_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(async_generator_request_map)");
        let break_point_map = roots.break_point_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(break_point_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(break_point_map)");
        let break_point_info_map = roots.break_point_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(break_point_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(break_point_info_map)");
        let bytecode_wrapper_map = roots.bytecode_wrapper_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(bytecode_wrapper_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(bytecode_wrapper_map)");
        let call_site_info_map = roots.call_site_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(call_site_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(call_site_info_map)");
        let class_boilerplate_map = roots.class_boilerplate_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(class_boilerplate_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(class_boilerplate_map)");
        let class_positions_map = roots.class_positions_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(class_positions_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(class_positions_map)");
        let code_wrapper_map = roots.code_wrapper_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(code_wrapper_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(code_wrapper_map)");
        let debug_script_scope_info_map = roots.debug_script_scope_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(debug_script_scope_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(debug_script_scope_info_map)");
        let enum_cache_map = roots.enum_cache_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(enum_cache_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(enum_cache_map)");
        let error_stack_data_map = roots.error_stack_data_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(error_stack_data_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(error_stack_data_map)");
        let for_in_enumerator_holder_map = roots.for_in_enumerator_holder_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(for_in_enumerator_holder_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(for_in_enumerator_holder_map)");
        let function_template_rare_data_map = roots.function_template_rare_data_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(function_template_rare_data_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(function_template_rare_data_map)");
        let module_request_map = roots.module_request_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(module_request_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(module_request_map)");
        let promise_capability_map = roots.promise_capability_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(promise_capability_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(promise_capability_map)");
        let promise_reaction_map = roots.promise_reaction_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(promise_reaction_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(promise_reaction_map)");
        let property_descriptor_object_map = roots.property_descriptor_object_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(property_descriptor_object_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(property_descriptor_object_map)");
        let prototype_info_map = roots.prototype_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(prototype_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(prototype_info_map)");
        let prototype_shared_closure_info_map = roots.prototype_shared_closure_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(prototype_shared_closure_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(prototype_shared_closure_info_map)");
        let regexp_boilerplate_description_map = roots.regexp_boilerplate_description_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(regexp_boilerplate_description_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(regexp_boilerplate_description_map)");
        let regexp_data_wrapper_map = roots.regexp_data_wrapper_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(regexp_data_wrapper_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(regexp_data_wrapper_map)");
        let script_map = roots.script_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(script_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(script_map)");
        let script_or_module_map = roots.script_or_module_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(script_or_module_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(script_or_module_map)");
        let module_info_entry_map = roots.module_info_entry_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(module_info_entry_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(module_info_entry_map)");
        let stack_frame_info_map = roots.stack_frame_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(stack_frame_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(stack_frame_info_map)");
        let stack_trace_info_map = roots.stack_trace_info_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(stack_trace_info_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(stack_trace_info_map)");
        let template_object_description_map = roots.template_object_description_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(template_object_description_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(template_object_description_map)");
        let tuple2_map = roots.tuple2_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(tuple2_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(tuple2_map)");
        let wasm_exception_tag_map = roots.wasm_exception_tag_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(wasm_exception_tag_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(wasm_exception_tag_map)");
        let allocation_site_map = roots.allocation_site_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(allocation_site_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(allocation_site_map)");
        let constructor_string = roots.constructor_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(constructor_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(constructor_string)");
        let next_string = roots.next_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(next_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(next_string)");
        let resolve_string = roots.resolve_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(resolve_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(resolve_string)");
        let then_string = roots.then_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(then_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(then_string)");
        let value_of_string = roots.value_of_string().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(value_of_string.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(valueOf_string)");
        let iterator_symbol = roots.iterator_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(iterator_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(iterator_symbol)");
        let match_all_symbol = roots.match_all_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(match_all_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(match_all_symbol)");
        let replace_symbol = roots.replace_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(replace_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(replace_symbol)");
        let species_symbol = roots.species_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(species_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(species_symbol)");
        let split_symbol = roots.split_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(split_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(split_symbol)");
        let to_primitive_symbol = roots.to_primitive_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(to_primitive_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(to_primitive_symbol)");
        let is_concat_spreadable_symbol = roots.is_concat_spreadable_symbol().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(is_concat_spreadable_symbol.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(is_concat_spreadable_symbol)");
        let load_handler1_map = roots.load_handler1_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(load_handler1_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(load_handler1_map)");
        let load_handler2_map = roots.load_handler2_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(load_handler2_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(load_handler2_map)");
        let load_handler3_map = roots.load_handler3_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(load_handler3_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(load_handler3_map)");
        let load_handler4_map = roots.load_handler4_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(load_handler4_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(load_handler4_map)");
        let load_handler5_map = roots.load_handler5_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(load_handler5_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(load_handler5_map)");
        let store_handler0_map = roots.store_handler0_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(store_handler0_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(store_handler0_map)");
        let store_handler1_map = roots.store_handler1_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(store_handler1_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(store_handler1_map)");
        let store_handler2_map = roots.store_handler2_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(store_handler2_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(store_handler2_map)");
        let store_handler3_map = roots.store_handler3_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(store_handler3_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(store_handler3_map)");
        let external_map = roots.external_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(external_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(external_map)");
        let message_object_map = roots.message_object_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(message_object_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(message_object_map)");
        let cpp_heap_external_map = roots.cpp_heap_external_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(cpp_heap_external_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(cpp_heap_external_map)");
        let cpp_gc_managed_base_map = roots.cpp_gc_managed_base_map().base.base;
        let _cmp = cmp_eq_impl_allocation_space(
            AllocationSpace::RO_SPACE,
            get_space_from_object(TaggedObject::from_tagged_impl(cpp_gc_managed_base_map.base)),
        );
        rt::check!(_cmp, v8_fatal, c"RO_SPACE == GetSpaceFromObject(cpp_gc_managed_base_map)");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRootsTestTestReadOnlyRootsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RootsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestReadOnlyRoots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/roots-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/roots-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/roots-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrRootsTestTestReadOnlyRootsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RootsTestTestReadOnlyRootsTest>>(
                    TestFactoryImplVtable::<RootsTestTestReadOnlyRootsTest>::new_roots_test_test_read_only_roots_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RootsTestTestReadOnlyRootsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ROOTS_TEST_TEST_READ_ONLY_ROOTS_TEST_VTABLE.0.0.slots as *const rt::Table;
        // The following tests check that all the roots accessible via ReadOnlyRoots are
        // in RO_SPACE.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsTestTestReadOnlyRootsTestVtable {
    pub destroy: unsafe fn(*mut RootsTestTestReadOnlyRootsTest),
    pub delete: unsafe fn(*mut RootsTestTestReadOnlyRootsTest),
    pub set_up: unsafe fn(*mut RootsTestTestReadOnlyRootsTest),
    pub tear_down: unsafe fn(*mut RootsTestTestReadOnlyRootsTest),
    pub test_body: unsafe fn(*mut RootsTestTestReadOnlyRootsTest),
    pub setup: unsafe fn(*mut RootsTestTestReadOnlyRootsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ROOTS_TEST_TEST_READ_ONLY_ROOTS_TEST_VTABLE: rt::Const<(rt::VTable<RootsTestTestReadOnlyRootsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RootsTestTestReadOnlyRootsTestVtable {
            destroy: RootsTestTestReadOnlyRootsTest::destroy,
            delete: |p0| unsafe {
                RootsTestTestReadOnlyRootsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RootsTestTestReadOnlyRootsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// Applies to objects in mutable root slots; specific slots may point into RO
/// space (e.g. because the slot value may change and only the initial value is
/// in RO space; or, because RO promotion dynamically decides whether to promote
/// the slot value to RO space).
pub unsafe fn can_be_in_read_only_space(factory: *mut Factory, object: Handle<Object>) -> bool {
    if Factory::api_private_symbol_table(factory).base.address() == object.base.address() {
        return true;
    }
    if Factory::api_symbol_table(factory).base.address() == object.base.address() {
        return true;
    }
    if Factory::basic_block_profiling_data(factory).base.address() == object.base.address() {
        return true;
    }
    if Factory::builtins_constants_table(factory).base.address() == object.base.address() {
        return true;
    }
    if Factory::current_microtask(factory).base.address() == object.base.address() {
        return true;
    }
    if Factory::detached_contexts(factory).base.address() == object.base.address() {
        return true;
    }
    if Factory::feedback_vectors_for_profiling_tools(factory).base.address() == object.base.address() {
        return true;
    }
    if Factory::shared_wasm_memories(factory).base.address() == object.base.address() {
        return true;
    }
    if Factory::materialized_objects(factory).base.address() == object.base.address() {
        return true;
    }
    if Factory::public_symbol_table(factory).base.address() == object.base.address() {
        return true;
    }
    if Factory::regexp_split_cache(factory).base.address() == object.base.address() {
        return true;
    }
    if Factory::serialized_global_proxy_sizes(factory).base.address() == object.base.address() {
        return true;
    }
    if Factory::serialized_objects(factory).base.address() == object.base.address() {
        return true;
    }
    if Factory::wasm_canonical_rtts(factory).base.address() == object.base.address() {
        return true;
    }
    if Factory::wasm_shared_canonical_rtts(factory).base.address() == object.base.address() {
        return true;
    }
    if Factory::weak_refs_keep_during_job(factory).base.address() == object.base.address() {
        return true;
    }
    // May be promoted to RO space, see read-only-promotion.h.
    if is_accessor_info(object.deref_object()) {
        return true;
    }
    if is_function_template_info(object.deref_object()) {
        return true;
    }
    if is_function_template_rare_data(object.deref_object()) {
        return true;
    }
    if is_shared_function_info(object.deref_object()) {
        return true;
    }
    false
}

/// Some mutable roots may initially point to undefined until they are properly
/// initialized.
pub unsafe fn is_uninitialized_hole(object: DirectHandle<Object>) -> bool {
    !is_trusted_object(object.deref_object()) && is_undefined_object(object.deref_object())
}

/// The following tests check that all the roots accessible via public Heap
/// accessors are not in RO_SPACE (with some exceptions, see
/// can_be_in_read_only_space).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsTestTestHeapRootsNotReadOnlyTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RootsTestTestHeapRootsNotReadOnlyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let heap = Isolate::heap(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let arguments_iterator_accessor =
            Handle::<Object>::from_handle::<AccessorInfo>(Factory::arguments_iterator_accessor(factory));
        let _cmp = cmp_eq_impl_object::<AccessorInfo>(
            arguments_iterator_accessor.deref_object(),
            Heap::arguments_iterator_accessor(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*arguments_iterator_accessor == heap->arguments_iterator_accessor()");
        if is_heap_object(arguments_iterator_accessor.deref_object())
            && !can_be_in_read_only_space(factory, arguments_iterator_accessor)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(arguments_iterator_accessor))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        arguments_iterator_accessor.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*arguments_iterator_accessor))"
            );
        }
        let array_length_accessor =
            Handle::<Object>::from_handle::<AccessorInfo>(Factory::array_length_accessor(factory));
        let _cmp =
            cmp_eq_impl_object::<AccessorInfo>(array_length_accessor.deref_object(), Heap::array_length_accessor(heap));
        rt::check!(_cmp, v8_fatal, c"*array_length_accessor == heap->array_length_accessor()");
        if is_heap_object(array_length_accessor.deref_object())
            && !can_be_in_read_only_space(factory, array_length_accessor)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(array_length_accessor))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(array_length_accessor.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_length_accessor))");
        }
        let bound_function_length_accessor =
            Handle::<Object>::from_handle::<AccessorInfo>(Factory::bound_function_length_accessor(factory));
        let _cmp = cmp_eq_impl_object::<AccessorInfo>(
            bound_function_length_accessor.deref_object(),
            Heap::bound_function_length_accessor(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*bound_function_length_accessor == heap->bound_function_length_accessor()");
        if is_heap_object(bound_function_length_accessor.deref_object())
            && !can_be_in_read_only_space(factory, bound_function_length_accessor)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(bound_function_length_accessor))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        bound_function_length_accessor.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*bound_function_length_accessor))"
            );
        }
        let bound_function_name_accessor =
            Handle::<Object>::from_handle::<AccessorInfo>(Factory::bound_function_name_accessor(factory));
        let _cmp = cmp_eq_impl_object::<AccessorInfo>(
            bound_function_name_accessor.deref_object(),
            Heap::bound_function_name_accessor(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*bound_function_name_accessor == heap->bound_function_name_accessor()");
        if is_heap_object(bound_function_name_accessor.deref_object())
            && !can_be_in_read_only_space(factory, bound_function_name_accessor)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(bound_function_name_accessor))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        bound_function_name_accessor.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*bound_function_name_accessor))"
            );
        }
        let function_name_accessor =
            Handle::<Object>::from_handle::<AccessorInfo>(Factory::function_name_accessor(factory));
        let _cmp = cmp_eq_impl_object::<AccessorInfo>(
            function_name_accessor.deref_object(),
            Heap::function_name_accessor(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*function_name_accessor == heap->function_name_accessor()");
        if is_heap_object(function_name_accessor.deref_object())
            && !can_be_in_read_only_space(factory, function_name_accessor)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(function_name_accessor))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(function_name_accessor.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*function_name_accessor))");
        }
        let function_length_accessor =
            Handle::<Object>::from_handle::<AccessorInfo>(Factory::function_length_accessor(factory));
        let _cmp = cmp_eq_impl_object::<AccessorInfo>(
            function_length_accessor.deref_object(),
            Heap::function_length_accessor(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*function_length_accessor == heap->function_length_accessor()");
        if is_heap_object(function_length_accessor.deref_object())
            && !can_be_in_read_only_space(factory, function_length_accessor)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(function_length_accessor))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(function_length_accessor.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*function_length_accessor))");
        }
        let function_prototype_accessor =
            Handle::<Object>::from_handle::<AccessorInfo>(Factory::function_prototype_accessor(factory));
        let _cmp = cmp_eq_impl_object::<AccessorInfo>(
            function_prototype_accessor.deref_object(),
            Heap::function_prototype_accessor(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*function_prototype_accessor == heap->function_prototype_accessor()");
        if is_heap_object(function_prototype_accessor.deref_object())
            && !can_be_in_read_only_space(factory, function_prototype_accessor)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(function_prototype_accessor))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        function_prototype_accessor.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*function_prototype_accessor))"
            );
        }
        let module_namespace_property_accessor =
            Handle::<Object>::from_handle::<AccessorInfo>(Factory::module_namespace_property_accessor(factory));
        let _cmp = cmp_eq_impl_object::<AccessorInfo>(
            module_namespace_property_accessor.deref_object(),
            Heap::module_namespace_property_accessor(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*module_namespace_property_accessor == heap->module_namespace_property_accessor()"
        );
        if is_heap_object(module_namespace_property_accessor.deref_object())
            && !can_be_in_read_only_space(factory, module_namespace_property_accessor)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(module_namespace_property_accessor))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        module_namespace_property_accessor.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*module_namespace_property_accessor))"
            );
        }
        let string_length_accessor =
            Handle::<Object>::from_handle::<AccessorInfo>(Factory::string_length_accessor(factory));
        let _cmp = cmp_eq_impl_object::<AccessorInfo>(
            string_length_accessor.deref_object(),
            Heap::string_length_accessor(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*string_length_accessor == heap->string_length_accessor()");
        if is_heap_object(string_length_accessor.deref_object())
            && !can_be_in_read_only_space(factory, string_length_accessor)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(string_length_accessor))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(string_length_accessor.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*string_length_accessor))");
        }
        let value_unavailable_accessor =
            Handle::<Object>::from_handle::<AccessorInfo>(Factory::value_unavailable_accessor(factory));
        let _cmp = cmp_eq_impl_object::<AccessorInfo>(
            value_unavailable_accessor.deref_object(),
            Heap::value_unavailable_accessor(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*value_unavailable_accessor == heap->value_unavailable_accessor()");
        if is_heap_object(value_unavailable_accessor.deref_object())
            && !can_be_in_read_only_space(factory, value_unavailable_accessor)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(value_unavailable_accessor))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        value_unavailable_accessor.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*value_unavailable_accessor))"
            );
        }
        let wrapped_function_length_accessor =
            Handle::<Object>::from_handle::<AccessorInfo>(Factory::wrapped_function_length_accessor(factory));
        let _cmp = cmp_eq_impl_object::<AccessorInfo>(
            wrapped_function_length_accessor.deref_object(),
            Heap::wrapped_function_length_accessor(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*wrapped_function_length_accessor == heap->wrapped_function_length_accessor()");
        if is_heap_object(wrapped_function_length_accessor.deref_object())
            && !can_be_in_read_only_space(factory, wrapped_function_length_accessor)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(wrapped_function_length_accessor))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        wrapped_function_length_accessor.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*wrapped_function_length_accessor))"
            );
        }
        let wrapped_function_name_accessor =
            Handle::<Object>::from_handle::<AccessorInfo>(Factory::wrapped_function_name_accessor(factory));
        let _cmp = cmp_eq_impl_object::<AccessorInfo>(
            wrapped_function_name_accessor.deref_object(),
            Heap::wrapped_function_name_accessor(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*wrapped_function_name_accessor == heap->wrapped_function_name_accessor()");
        if is_heap_object(wrapped_function_name_accessor.deref_object())
            && !can_be_in_read_only_space(factory, wrapped_function_name_accessor)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(wrapped_function_name_accessor))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        wrapped_function_name_accessor.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*wrapped_function_name_accessor))"
            );
        }
        let lazy_closure_accessor =
            Handle::<Object>::from_handle::<AccessorInfo>(Factory::lazy_closure_accessor(factory));
        let _cmp =
            cmp_eq_impl_object::<AccessorInfo>(lazy_closure_accessor.deref_object(), Heap::lazy_closure_accessor(heap));
        rt::check!(_cmp, v8_fatal, c"*lazy_closure_accessor == heap->lazy_closure_accessor()");
        if is_heap_object(lazy_closure_accessor.deref_object())
            && !can_be_in_read_only_space(factory, lazy_closure_accessor)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(lazy_closure_accessor))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(lazy_closure_accessor.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*lazy_closure_accessor))");
        }
        let empty_script = Handle::<Object>::from_handle::<Script>(Factory::empty_script(factory));
        let _cmp = cmp_eq_impl_object::<Script>(empty_script.deref_object(), Heap::empty_script(heap));
        rt::check!(_cmp, v8_fatal, c"*empty_script == heap->empty_script()");
        if is_heap_object(empty_script.deref_object())
            && !can_be_in_read_only_space(factory, empty_script)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(empty_script))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(empty_script.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*empty_script))");
        }
        let no_elements_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::no_elements_protector(factory));
        let _cmp =
            cmp_eq_impl_object::<PropertyCell>(no_elements_protector.deref_object(), Heap::no_elements_protector(heap));
        rt::check!(_cmp, v8_fatal, c"*no_elements_protector == heap->no_elements_protector()");
        if is_heap_object(no_elements_protector.deref_object())
            && !can_be_in_read_only_space(factory, no_elements_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(no_elements_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(no_elements_protector.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*no_elements_protector))");
        }
        let mega_dom_protector = Handle::<Object>::from_handle::<PropertyCell>(Factory::mega_dom_protector(factory));
        let _cmp =
            cmp_eq_impl_object::<PropertyCell>(mega_dom_protector.deref_object(), Heap::mega_dom_protector(heap));
        rt::check!(_cmp, v8_fatal, c"*mega_dom_protector == heap->mega_dom_protector()");
        if is_heap_object(mega_dom_protector.deref_object())
            && !can_be_in_read_only_space(factory, mega_dom_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(mega_dom_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(mega_dom_protector.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*mega_dom_protector))");
        }
        let no_profiling_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::no_profiling_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            no_profiling_protector.deref_object(),
            Heap::no_profiling_protector(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*no_profiling_protector == heap->no_profiling_protector()");
        if is_heap_object(no_profiling_protector.deref_object())
            && !can_be_in_read_only_space(factory, no_profiling_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(no_profiling_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(no_profiling_protector.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*no_profiling_protector))");
        }
        let no_undetectable_objects_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::no_undetectable_objects_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            no_undetectable_objects_protector.deref_object(),
            Heap::no_undetectable_objects_protector(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*no_undetectable_objects_protector == heap->no_undetectable_objects_protector()");
        if is_heap_object(no_undetectable_objects_protector.deref_object())
            && !can_be_in_read_only_space(factory, no_undetectable_objects_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(no_undetectable_objects_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        no_undetectable_objects_protector.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*no_undetectable_objects_protector))"
            );
        }
        let is_concat_spreadable_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::is_concat_spreadable_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            is_concat_spreadable_protector.deref_object(),
            Heap::is_concat_spreadable_protector(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*is_concat_spreadable_protector == heap->is_concat_spreadable_protector()");
        if is_heap_object(is_concat_spreadable_protector.deref_object())
            && !can_be_in_read_only_space(factory, is_concat_spreadable_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(is_concat_spreadable_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        is_concat_spreadable_protector.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*is_concat_spreadable_protector))"
            );
        }
        let array_species_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::array_species_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            array_species_protector.deref_object(),
            Heap::array_species_protector(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*array_species_protector == heap->array_species_protector()");
        if is_heap_object(array_species_protector.deref_object())
            && !can_be_in_read_only_space(factory, array_species_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(array_species_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(array_species_protector.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_species_protector))");
        }
        let typed_array_species_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::typed_array_species_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            typed_array_species_protector.deref_object(),
            Heap::typed_array_species_protector(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*typed_array_species_protector == heap->typed_array_species_protector()");
        if is_heap_object(typed_array_species_protector.deref_object())
            && !can_be_in_read_only_space(factory, typed_array_species_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(typed_array_species_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        typed_array_species_protector.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*typed_array_species_protector))"
            );
        }
        let no_date_time_configuration_change_protector = Handle::<Object>::from_handle::<PropertyCell>(
            Factory::no_date_time_configuration_change_protector(factory),
        );
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            no_date_time_configuration_change_protector.deref_object(),
            Heap::no_date_time_configuration_change_protector(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*no_date_time_configuration_change_protector == heap->no_date_time_configuration_change_protector()"
        );
        if is_heap_object(no_date_time_configuration_change_protector.deref_object())
            && !can_be_in_read_only_space(factory, no_date_time_configuration_change_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(no_date_time_configuration_change_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        no_date_time_configuration_change_protector.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*no_date_time_configuration_change_protector))"
            );
        }
        let promise_species_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::promise_species_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            promise_species_protector.deref_object(),
            Heap::promise_species_protector(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*promise_species_protector == heap->promise_species_protector()");
        if is_heap_object(promise_species_protector.deref_object())
            && !can_be_in_read_only_space(factory, promise_species_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(promise_species_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        promise_species_protector.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_species_protector))");
        }
        let regexp_species_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::regexp_species_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            regexp_species_protector.deref_object(),
            Heap::regexp_species_protector(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*regexp_species_protector == heap->regexp_species_protector()");
        if is_heap_object(regexp_species_protector.deref_object())
            && !can_be_in_read_only_space(factory, regexp_species_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(regexp_species_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(regexp_species_protector.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*regexp_species_protector))");
        }
        let string_length_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::string_length_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            string_length_protector.deref_object(),
            Heap::string_length_protector(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*string_length_protector == heap->string_length_protector()");
        if is_heap_object(string_length_protector.deref_object())
            && !can_be_in_read_only_space(factory, string_length_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(string_length_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(string_length_protector.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*string_length_protector))");
        }
        let array_iterator_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::array_iterator_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            array_iterator_protector.deref_object(),
            Heap::array_iterator_protector(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*array_iterator_protector == heap->array_iterator_protector()");
        if is_heap_object(array_iterator_protector.deref_object())
            && !can_be_in_read_only_space(factory, array_iterator_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(array_iterator_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(array_iterator_protector.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_iterator_protector))");
        }
        let array_buffer_detaching_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::array_buffer_detaching_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            array_buffer_detaching_protector.deref_object(),
            Heap::array_buffer_detaching_protector(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*array_buffer_detaching_protector == heap->array_buffer_detaching_protector()");
        if is_heap_object(array_buffer_detaching_protector.deref_object())
            && !can_be_in_read_only_space(factory, array_buffer_detaching_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(array_buffer_detaching_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        array_buffer_detaching_protector.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_buffer_detaching_protector))"
            );
        }
        let array_buffer_mutable_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::array_buffer_mutable_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            array_buffer_mutable_protector.deref_object(),
            Heap::array_buffer_mutable_protector(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*array_buffer_mutable_protector == heap->array_buffer_mutable_protector()");
        if is_heap_object(array_buffer_mutable_protector.deref_object())
            && !can_be_in_read_only_space(factory, array_buffer_mutable_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(array_buffer_mutable_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        array_buffer_mutable_protector.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_buffer_mutable_protector))"
            );
        }
        let promise_hook_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::promise_hook_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            promise_hook_protector.deref_object(),
            Heap::promise_hook_protector(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*promise_hook_protector == heap->promise_hook_protector()");
        if is_heap_object(promise_hook_protector.deref_object())
            && !can_be_in_read_only_space(factory, promise_hook_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(promise_hook_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(promise_hook_protector.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_hook_protector))");
        }
        let promise_resolve_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::promise_resolve_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            promise_resolve_protector.deref_object(),
            Heap::promise_resolve_protector(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*promise_resolve_protector == heap->promise_resolve_protector()");
        if is_heap_object(promise_resolve_protector.deref_object())
            && !can_be_in_read_only_space(factory, promise_resolve_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(promise_resolve_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        promise_resolve_protector.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_resolve_protector))");
        }
        let map_iterator_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::map_iterator_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            map_iterator_protector.deref_object(),
            Heap::map_iterator_protector(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*map_iterator_protector == heap->map_iterator_protector()");
        if is_heap_object(map_iterator_protector.deref_object())
            && !can_be_in_read_only_space(factory, map_iterator_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(map_iterator_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(map_iterator_protector.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*map_iterator_protector))");
        }
        let promise_then_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::promise_then_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            promise_then_protector.deref_object(),
            Heap::promise_then_protector(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*promise_then_protector == heap->promise_then_protector()");
        if is_heap_object(promise_then_protector.deref_object())
            && !can_be_in_read_only_space(factory, promise_then_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(promise_then_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(promise_then_protector.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_then_protector))");
        }
        let set_iterator_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::set_iterator_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            set_iterator_protector.deref_object(),
            Heap::set_iterator_protector(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*set_iterator_protector == heap->set_iterator_protector()");
        if is_heap_object(set_iterator_protector.deref_object())
            && !can_be_in_read_only_space(factory, set_iterator_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(set_iterator_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(set_iterator_protector.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*set_iterator_protector))");
        }
        let string_iterator_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::string_iterator_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            string_iterator_protector.deref_object(),
            Heap::string_iterator_protector(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*string_iterator_protector == heap->string_iterator_protector()");
        if is_heap_object(string_iterator_protector.deref_object())
            && !can_be_in_read_only_space(factory, string_iterator_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(string_iterator_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        string_iterator_protector.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*string_iterator_protector))");
        }
        let string_wrapper_to_primitive_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::string_wrapper_to_primitive_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            string_wrapper_to_primitive_protector.deref_object(),
            Heap::string_wrapper_to_primitive_protector(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*string_wrapper_to_primitive_protector == heap->string_wrapper_to_primitive_protector()"
        );
        if is_heap_object(string_wrapper_to_primitive_protector.deref_object())
            && !can_be_in_read_only_space(factory, string_wrapper_to_primitive_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(string_wrapper_to_primitive_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        string_wrapper_to_primitive_protector.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*string_wrapper_to_primitive_protector))"
            );
        }
        let number_string_not_regexp_like_protector =
            Handle::<Object>::from_handle::<PropertyCell>(Factory::number_string_not_regexp_like_protector(factory));
        let _cmp = cmp_eq_impl_object::<PropertyCell>(
            number_string_not_regexp_like_protector.deref_object(),
            Heap::number_string_not_regexp_like_protector(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*number_string_not_regexp_like_protector == heap->number_string_not_regexp_like_protector()"
        );
        if is_heap_object(number_string_not_regexp_like_protector.deref_object())
            && !can_be_in_read_only_space(factory, number_string_not_regexp_like_protector)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(number_string_not_regexp_like_protector))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        number_string_not_regexp_like_protector.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*number_string_not_regexp_like_protector))"
            );
        }
        let string_split_cache = Handle::<Object>::from_handle::<FixedArray>(Factory::string_split_cache(factory));
        let _cmp = cmp_eq_impl_object::<FixedArray>(string_split_cache.deref_object(), Heap::string_split_cache(heap));
        rt::check!(_cmp, v8_fatal, c"*string_split_cache == heap->string_split_cache()");
        if is_heap_object(string_split_cache.deref_object())
            && !can_be_in_read_only_space(factory, string_split_cache)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(string_split_cache))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(string_split_cache.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*string_split_cache))");
        }
        let regexp_multiple_cache =
            Handle::<Object>::from_handle::<FixedArray>(Factory::regexp_multiple_cache(factory));
        let _cmp =
            cmp_eq_impl_object::<FixedArray>(regexp_multiple_cache.deref_object(), Heap::regexp_multiple_cache(heap));
        rt::check!(_cmp, v8_fatal, c"*regexp_multiple_cache == heap->regexp_multiple_cache()");
        if is_heap_object(regexp_multiple_cache.deref_object())
            && !can_be_in_read_only_space(factory, regexp_multiple_cache)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(regexp_multiple_cache))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(regexp_multiple_cache.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*regexp_multiple_cache))");
        }
        let regexp_match_global_atom_cache =
            Handle::<Object>::from_handle::<FixedArray>(Factory::regexp_match_global_atom_cache(factory));
        let _cmp = cmp_eq_impl_object::<FixedArray>(
            regexp_match_global_atom_cache.deref_object(),
            Heap::regexp_match_global_atom_cache(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*regexp_match_global_atom_cache == heap->regexp_match_global_atom_cache()");
        if is_heap_object(regexp_match_global_atom_cache.deref_object())
            && !can_be_in_read_only_space(factory, regexp_match_global_atom_cache)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(regexp_match_global_atom_cache))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        regexp_match_global_atom_cache.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*regexp_match_global_atom_cache))"
            );
        }
        let builtins_constants_table =
            Handle::<Object>::from_handle::<FixedArray>(Factory::builtins_constants_table(factory));
        let _cmp = cmp_eq_impl_object::<FixedArray>(
            builtins_constants_table.deref_object(),
            Heap::builtins_constants_table(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*builtins_constants_table == heap->builtins_constants_table()");
        if is_heap_object(builtins_constants_table.deref_object())
            && !can_be_in_read_only_space(factory, builtins_constants_table)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(builtins_constants_table))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(builtins_constants_table.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*builtins_constants_table))");
        }
        let source_text_module_execute_async_module_fulfilled_sfi = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::source_text_module_execute_async_module_fulfilled_sfi(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            source_text_module_execute_async_module_fulfilled_sfi.deref_object(),
            Heap::source_text_module_execute_async_module_fulfilled_sfi(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*source_text_module_execute_async_module_fulfilled_sfi == heap->source_text_module_execute_async_module_fulfilled_sfi()");
        if is_heap_object(source_text_module_execute_async_module_fulfilled_sfi.deref_object())
            && !can_be_in_read_only_space(factory, source_text_module_execute_async_module_fulfilled_sfi)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                source_text_module_execute_async_module_fulfilled_sfi,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        source_text_module_execute_async_module_fulfilled_sfi.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*source_text_module_execute_async_module_fulfilled_sfi))");
        }
        let source_text_module_execute_async_module_rejected_sfi = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::source_text_module_execute_async_module_rejected_sfi(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            source_text_module_execute_async_module_rejected_sfi.deref_object(),
            Heap::source_text_module_execute_async_module_rejected_sfi(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*source_text_module_execute_async_module_rejected_sfi == heap->source_text_module_execute_async_module_rejected_sfi()");
        if is_heap_object(source_text_module_execute_async_module_rejected_sfi.deref_object())
            && !can_be_in_read_only_space(factory, source_text_module_execute_async_module_rejected_sfi)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                source_text_module_execute_async_module_rejected_sfi,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        source_text_module_execute_async_module_rejected_sfi.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*source_text_module_execute_async_module_rejected_sfi))");
        }
        let async_disposable_stack_on_fulfilled_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::async_disposable_stack_on_fulfilled_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            async_disposable_stack_on_fulfilled_shared_fun.deref_object(),
            Heap::async_disposable_stack_on_fulfilled_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*async_disposable_stack_on_fulfilled_shared_fun == heap->async_disposable_stack_on_fulfilled_shared_fun()");
        if is_heap_object(async_disposable_stack_on_fulfilled_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, async_disposable_stack_on_fulfilled_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                async_disposable_stack_on_fulfilled_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        async_disposable_stack_on_fulfilled_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_disposable_stack_on_fulfilled_shared_fun))"
            );
        }
        let async_disposable_stack_on_rejected_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::async_disposable_stack_on_rejected_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            async_disposable_stack_on_rejected_shared_fun.deref_object(),
            Heap::async_disposable_stack_on_rejected_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*async_disposable_stack_on_rejected_shared_fun == heap->async_disposable_stack_on_rejected_shared_fun()"
        );
        if is_heap_object(async_disposable_stack_on_rejected_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, async_disposable_stack_on_rejected_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                async_disposable_stack_on_rejected_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        async_disposable_stack_on_rejected_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_disposable_stack_on_rejected_shared_fun))"
            );
        }
        let async_dispose_from_sync_dispose_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::async_dispose_from_sync_dispose_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            async_dispose_from_sync_dispose_shared_fun.deref_object(),
            Heap::async_dispose_from_sync_dispose_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*async_dispose_from_sync_dispose_shared_fun == heap->async_dispose_from_sync_dispose_shared_fun()"
        );
        if is_heap_object(async_dispose_from_sync_dispose_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, async_dispose_from_sync_dispose_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(async_dispose_from_sync_dispose_shared_fun))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        async_dispose_from_sync_dispose_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_dispose_from_sync_dispose_shared_fun))"
            );
        }
        let proxy_revoke_shared_fun =
            Handle::<Object>::from_handle::<SharedFunctionInfo>(Factory::proxy_revoke_shared_fun(factory));
        let _cmp = cmp_eq_impl_shared_function_info_2(
            proxy_revoke_shared_fun.deref_object(),
            Heap::proxy_revoke_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*proxy_revoke_shared_fun == heap->proxy_revoke_shared_fun()");
        if is_heap_object(proxy_revoke_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, proxy_revoke_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(proxy_revoke_shared_fun))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(proxy_revoke_shared_fun.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*proxy_revoke_shared_fun))");
        }
        let async_from_sync_iterator_close_sync_and_rethrow_shared_fun =
            Handle::<Object>::from_handle::<SharedFunctionInfo>(
                Factory::async_from_sync_iterator_close_sync_and_rethrow_shared_fun(factory),
            );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            async_from_sync_iterator_close_sync_and_rethrow_shared_fun.deref_object(),
            Heap::async_from_sync_iterator_close_sync_and_rethrow_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*async_from_sync_iterator_close_sync_and_rethrow_shared_fun == heap->async_from_sync_iterator_close_sync_and_rethrow_shared_fun()");
        if is_heap_object(async_from_sync_iterator_close_sync_and_rethrow_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, async_from_sync_iterator_close_sync_and_rethrow_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                async_from_sync_iterator_close_sync_and_rethrow_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        async_from_sync_iterator_close_sync_and_rethrow_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_from_sync_iterator_close_sync_and_rethrow_shared_fun))");
        }
        let async_function_await_reject_closure_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::async_function_await_reject_closure_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            async_function_await_reject_closure_shared_fun.deref_object(),
            Heap::async_function_await_reject_closure_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*async_function_await_reject_closure_shared_fun == heap->async_function_await_reject_closure_shared_fun()");
        if is_heap_object(async_function_await_reject_closure_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, async_function_await_reject_closure_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                async_function_await_reject_closure_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        async_function_await_reject_closure_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_function_await_reject_closure_shared_fun))"
            );
        }
        let async_function_await_resolve_closure_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::async_function_await_resolve_closure_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            async_function_await_resolve_closure_shared_fun.deref_object(),
            Heap::async_function_await_resolve_closure_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*async_function_await_resolve_closure_shared_fun == heap->async_function_await_resolve_closure_shared_fun()");
        if is_heap_object(async_function_await_resolve_closure_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, async_function_await_resolve_closure_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                async_function_await_resolve_closure_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        async_function_await_resolve_closure_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_function_await_resolve_closure_shared_fun))"
            );
        }
        let async_generator_await_reject_closure_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::async_generator_await_reject_closure_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            async_generator_await_reject_closure_shared_fun.deref_object(),
            Heap::async_generator_await_reject_closure_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*async_generator_await_reject_closure_shared_fun == heap->async_generator_await_reject_closure_shared_fun()");
        if is_heap_object(async_generator_await_reject_closure_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, async_generator_await_reject_closure_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                async_generator_await_reject_closure_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        async_generator_await_reject_closure_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_generator_await_reject_closure_shared_fun))"
            );
        }
        let async_generator_await_resolve_closure_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::async_generator_await_resolve_closure_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            async_generator_await_resolve_closure_shared_fun.deref_object(),
            Heap::async_generator_await_resolve_closure_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*async_generator_await_resolve_closure_shared_fun == heap->async_generator_await_resolve_closure_shared_fun()");
        if is_heap_object(async_generator_await_resolve_closure_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, async_generator_await_resolve_closure_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                async_generator_await_resolve_closure_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        async_generator_await_resolve_closure_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_generator_await_resolve_closure_shared_fun))"
            );
        }
        let async_generator_yield_with_await_resolve_closure_shared_fun =
            Handle::<Object>::from_handle::<SharedFunctionInfo>(
                Factory::async_generator_yield_with_await_resolve_closure_shared_fun(factory),
            );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            async_generator_yield_with_await_resolve_closure_shared_fun.deref_object(),
            Heap::async_generator_yield_with_await_resolve_closure_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*async_generator_yield_with_await_resolve_closure_shared_fun == heap->async_generator_yield_with_await_resolve_closure_shared_fun()");
        if is_heap_object(async_generator_yield_with_await_resolve_closure_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, async_generator_yield_with_await_resolve_closure_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                async_generator_yield_with_await_resolve_closure_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        async_generator_yield_with_await_resolve_closure_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_generator_yield_with_await_resolve_closure_shared_fun))");
        }
        let async_generator_return_closed_resolve_closure_shared_fun =
            Handle::<Object>::from_handle::<SharedFunctionInfo>(
                Factory::async_generator_return_closed_resolve_closure_shared_fun(factory),
            );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            async_generator_return_closed_resolve_closure_shared_fun.deref_object(),
            Heap::async_generator_return_closed_resolve_closure_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*async_generator_return_closed_resolve_closure_shared_fun == heap->async_generator_return_closed_resolve_closure_shared_fun()");
        if is_heap_object(async_generator_return_closed_resolve_closure_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, async_generator_return_closed_resolve_closure_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                async_generator_return_closed_resolve_closure_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        async_generator_return_closed_resolve_closure_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_generator_return_closed_resolve_closure_shared_fun))");
        }
        let async_generator_return_closed_reject_closure_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::async_generator_return_closed_reject_closure_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            async_generator_return_closed_reject_closure_shared_fun.deref_object(),
            Heap::async_generator_return_closed_reject_closure_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*async_generator_return_closed_reject_closure_shared_fun == heap->async_generator_return_closed_reject_closure_shared_fun()");
        if is_heap_object(async_generator_return_closed_reject_closure_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, async_generator_return_closed_reject_closure_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                async_generator_return_closed_reject_closure_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        async_generator_return_closed_reject_closure_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_generator_return_closed_reject_closure_shared_fun))");
        }
        let async_generator_return_resolve_closure_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::async_generator_return_resolve_closure_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            async_generator_return_resolve_closure_shared_fun.deref_object(),
            Heap::async_generator_return_resolve_closure_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*async_generator_return_resolve_closure_shared_fun == heap->async_generator_return_resolve_closure_shared_fun()");
        if is_heap_object(async_generator_return_resolve_closure_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, async_generator_return_resolve_closure_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                async_generator_return_resolve_closure_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        async_generator_return_resolve_closure_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_generator_return_resolve_closure_shared_fun))"
            );
        }
        let async_iterator_value_unwrap_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::async_iterator_value_unwrap_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            async_iterator_value_unwrap_shared_fun.deref_object(),
            Heap::async_iterator_value_unwrap_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*async_iterator_value_unwrap_shared_fun == heap->async_iterator_value_unwrap_shared_fun()"
        );
        if is_heap_object(async_iterator_value_unwrap_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, async_iterator_value_unwrap_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(async_iterator_value_unwrap_shared_fun))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        async_iterator_value_unwrap_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_iterator_value_unwrap_shared_fun))"
            );
        }
        let array_from_async_array_like_on_fulfilled_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::array_from_async_array_like_on_fulfilled_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            array_from_async_array_like_on_fulfilled_shared_fun.deref_object(),
            Heap::array_from_async_array_like_on_fulfilled_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*array_from_async_array_like_on_fulfilled_shared_fun == heap->array_from_async_array_like_on_fulfilled_shared_fun()");
        if is_heap_object(array_from_async_array_like_on_fulfilled_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, array_from_async_array_like_on_fulfilled_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                array_from_async_array_like_on_fulfilled_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        array_from_async_array_like_on_fulfilled_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_from_async_array_like_on_fulfilled_shared_fun))");
        }
        let array_from_async_array_like_on_rejected_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::array_from_async_array_like_on_rejected_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            array_from_async_array_like_on_rejected_shared_fun.deref_object(),
            Heap::array_from_async_array_like_on_rejected_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*array_from_async_array_like_on_rejected_shared_fun == heap->array_from_async_array_like_on_rejected_shared_fun()");
        if is_heap_object(array_from_async_array_like_on_rejected_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, array_from_async_array_like_on_rejected_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                array_from_async_array_like_on_rejected_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        array_from_async_array_like_on_rejected_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_from_async_array_like_on_rejected_shared_fun))");
        }
        let array_from_async_iterable_on_fulfilled_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::array_from_async_iterable_on_fulfilled_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            array_from_async_iterable_on_fulfilled_shared_fun.deref_object(),
            Heap::array_from_async_iterable_on_fulfilled_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*array_from_async_iterable_on_fulfilled_shared_fun == heap->array_from_async_iterable_on_fulfilled_shared_fun()");
        if is_heap_object(array_from_async_iterable_on_fulfilled_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, array_from_async_iterable_on_fulfilled_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                array_from_async_iterable_on_fulfilled_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        array_from_async_iterable_on_fulfilled_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_from_async_iterable_on_fulfilled_shared_fun))"
            );
        }
        let array_from_async_iterable_on_rejected_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::array_from_async_iterable_on_rejected_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            array_from_async_iterable_on_rejected_shared_fun.deref_object(),
            Heap::array_from_async_iterable_on_rejected_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*array_from_async_iterable_on_rejected_shared_fun == heap->array_from_async_iterable_on_rejected_shared_fun()");
        if is_heap_object(array_from_async_iterable_on_rejected_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, array_from_async_iterable_on_rejected_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                array_from_async_iterable_on_rejected_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        array_from_async_iterable_on_rejected_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_from_async_iterable_on_rejected_shared_fun))"
            );
        }
        let promise_capability_default_resolve_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::promise_capability_default_resolve_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            promise_capability_default_resolve_shared_fun.deref_object(),
            Heap::promise_capability_default_resolve_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*promise_capability_default_resolve_shared_fun == heap->promise_capability_default_resolve_shared_fun()"
        );
        if is_heap_object(promise_capability_default_resolve_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, promise_capability_default_resolve_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                promise_capability_default_resolve_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        promise_capability_default_resolve_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_capability_default_resolve_shared_fun))"
            );
        }
        let promise_capability_default_reject_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::promise_capability_default_reject_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            promise_capability_default_reject_shared_fun.deref_object(),
            Heap::promise_capability_default_reject_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*promise_capability_default_reject_shared_fun == heap->promise_capability_default_reject_shared_fun()"
        );
        if is_heap_object(promise_capability_default_reject_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, promise_capability_default_reject_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(promise_capability_default_reject_shared_fun))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        promise_capability_default_reject_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_capability_default_reject_shared_fun))"
            );
        }
        let promise_get_capabilities_executor_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::promise_get_capabilities_executor_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            promise_get_capabilities_executor_shared_fun.deref_object(),
            Heap::promise_get_capabilities_executor_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*promise_get_capabilities_executor_shared_fun == heap->promise_get_capabilities_executor_shared_fun()"
        );
        if is_heap_object(promise_get_capabilities_executor_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, promise_get_capabilities_executor_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(promise_get_capabilities_executor_shared_fun))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        promise_get_capabilities_executor_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_get_capabilities_executor_shared_fun))"
            );
        }
        let promise_all_settled_resolve_element_closure_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::promise_all_settled_resolve_element_closure_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            promise_all_settled_resolve_element_closure_shared_fun.deref_object(),
            Heap::promise_all_settled_resolve_element_closure_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*promise_all_settled_resolve_element_closure_shared_fun == heap->promise_all_settled_resolve_element_closure_shared_fun()");
        if is_heap_object(promise_all_settled_resolve_element_closure_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, promise_all_settled_resolve_element_closure_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                promise_all_settled_resolve_element_closure_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        promise_all_settled_resolve_element_closure_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_all_settled_resolve_element_closure_shared_fun))");
        }
        let promise_all_settled_reject_element_closure_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::promise_all_settled_reject_element_closure_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            promise_all_settled_reject_element_closure_shared_fun.deref_object(),
            Heap::promise_all_settled_reject_element_closure_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*promise_all_settled_reject_element_closure_shared_fun == heap->promise_all_settled_reject_element_closure_shared_fun()");
        if is_heap_object(promise_all_settled_reject_element_closure_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, promise_all_settled_reject_element_closure_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                promise_all_settled_reject_element_closure_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        promise_all_settled_reject_element_closure_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_all_settled_reject_element_closure_shared_fun))");
        }
        let promise_all_resolve_element_closure_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::promise_all_resolve_element_closure_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            promise_all_resolve_element_closure_shared_fun.deref_object(),
            Heap::promise_all_resolve_element_closure_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*promise_all_resolve_element_closure_shared_fun == heap->promise_all_resolve_element_closure_shared_fun()");
        if is_heap_object(promise_all_resolve_element_closure_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, promise_all_resolve_element_closure_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                promise_all_resolve_element_closure_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        promise_all_resolve_element_closure_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_all_resolve_element_closure_shared_fun))"
            );
        }
        let promise_any_reject_element_closure_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::promise_any_reject_element_closure_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            promise_any_reject_element_closure_shared_fun.deref_object(),
            Heap::promise_any_reject_element_closure_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*promise_any_reject_element_closure_shared_fun == heap->promise_any_reject_element_closure_shared_fun()"
        );
        if is_heap_object(promise_any_reject_element_closure_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, promise_any_reject_element_closure_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                promise_any_reject_element_closure_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        promise_any_reject_element_closure_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_any_reject_element_closure_shared_fun))"
            );
        }
        let promise_thrower_finally_shared_fun =
            Handle::<Object>::from_handle::<SharedFunctionInfo>(Factory::promise_thrower_finally_shared_fun(factory));
        let _cmp = cmp_eq_impl_shared_function_info_2(
            promise_thrower_finally_shared_fun.deref_object(),
            Heap::promise_thrower_finally_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*promise_thrower_finally_shared_fun == heap->promise_thrower_finally_shared_fun()"
        );
        if is_heap_object(promise_thrower_finally_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, promise_thrower_finally_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(promise_thrower_finally_shared_fun))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        promise_thrower_finally_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_thrower_finally_shared_fun))"
            );
        }
        let promise_value_thunk_finally_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::promise_value_thunk_finally_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            promise_value_thunk_finally_shared_fun.deref_object(),
            Heap::promise_value_thunk_finally_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*promise_value_thunk_finally_shared_fun == heap->promise_value_thunk_finally_shared_fun()"
        );
        if is_heap_object(promise_value_thunk_finally_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, promise_value_thunk_finally_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(promise_value_thunk_finally_shared_fun))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        promise_value_thunk_finally_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_value_thunk_finally_shared_fun))"
            );
        }
        let promise_then_finally_shared_fun =
            Handle::<Object>::from_handle::<SharedFunctionInfo>(Factory::promise_then_finally_shared_fun(factory));
        let _cmp = cmp_eq_impl_shared_function_info_2(
            promise_then_finally_shared_fun.deref_object(),
            Heap::promise_then_finally_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*promise_then_finally_shared_fun == heap->promise_then_finally_shared_fun()");
        if is_heap_object(promise_then_finally_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, promise_then_finally_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(promise_then_finally_shared_fun))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        promise_then_finally_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_then_finally_shared_fun))"
            );
        }
        let promise_catch_finally_shared_fun =
            Handle::<Object>::from_handle::<SharedFunctionInfo>(Factory::promise_catch_finally_shared_fun(factory));
        let _cmp = cmp_eq_impl_shared_function_info_2(
            promise_catch_finally_shared_fun.deref_object(),
            Heap::promise_catch_finally_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*promise_catch_finally_shared_fun == heap->promise_catch_finally_shared_fun()");
        if is_heap_object(promise_catch_finally_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, promise_catch_finally_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(promise_catch_finally_shared_fun))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        promise_catch_finally_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_catch_finally_shared_fun))"
            );
        }
        let shadow_realm_import_value_fulfilled_shared_fun = Handle::<Object>::from_handle::<SharedFunctionInfo>(
            Factory::shadow_realm_import_value_fulfilled_shared_fun(factory),
        );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            shadow_realm_import_value_fulfilled_shared_fun.deref_object(),
            Heap::shadow_realm_import_value_fulfilled_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*shadow_realm_import_value_fulfilled_shared_fun == heap->shadow_realm_import_value_fulfilled_shared_fun()");
        if is_heap_object(shadow_realm_import_value_fulfilled_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, shadow_realm_import_value_fulfilled_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                shadow_realm_import_value_fulfilled_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        shadow_realm_import_value_fulfilled_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*shadow_realm_import_value_fulfilled_shared_fun))"
            );
        }
        let async_iterator_prototype_async_dispose_resolve_closure_shared_fun =
            Handle::<Object>::from_handle::<SharedFunctionInfo>(
                Factory::async_iterator_prototype_async_dispose_resolve_closure_shared_fun(factory),
            );
        let _cmp = cmp_eq_impl_shared_function_info_2(
            async_iterator_prototype_async_dispose_resolve_closure_shared_fun.deref_object(),
            Heap::async_iterator_prototype_async_dispose_resolve_closure_shared_fun(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*async_iterator_prototype_async_dispose_resolve_closure_shared_fun == heap->async_iterator_prototype_async_dispose_resolve_closure_shared_fun()");
        if is_heap_object(async_iterator_prototype_async_dispose_resolve_closure_shared_fun.deref_object())
            && !can_be_in_read_only_space(factory, async_iterator_prototype_async_dispose_resolve_closure_shared_fun)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(
                async_iterator_prototype_async_dispose_resolve_closure_shared_fun,
            ))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        async_iterator_prototype_async_dispose_resolve_closure_shared_fun.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_iterator_prototype_async_dispose_resolve_closure_shared_fun))");
        }
        let empty_trusted_byte_array =
            Handle::<Object>::from_handle::<TrustedByteArray>(Factory::empty_trusted_byte_array(factory));
        let _cmp = cmp_eq_impl_object::<TrustedByteArray>(
            empty_trusted_byte_array.deref_object(),
            Heap::empty_trusted_byte_array(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*empty_trusted_byte_array == heap->empty_trusted_byte_array()");
        if is_heap_object(empty_trusted_byte_array.deref_object())
            && !can_be_in_read_only_space(factory, empty_trusted_byte_array)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(empty_trusted_byte_array))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(empty_trusted_byte_array.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*empty_trusted_byte_array))");
        }
        let empty_trusted_fixed_array =
            Handle::<Object>::from_handle::<TrustedFixedArray>(Factory::empty_trusted_fixed_array(factory));
        let _cmp = cmp_eq_impl_object::<TrustedFixedArray>(
            empty_trusted_fixed_array.deref_object(),
            Heap::empty_trusted_fixed_array(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*empty_trusted_fixed_array == heap->empty_trusted_fixed_array()");
        if is_heap_object(empty_trusted_fixed_array.deref_object())
            && !can_be_in_read_only_space(factory, empty_trusted_fixed_array)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(empty_trusted_fixed_array))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        empty_trusted_fixed_array.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*empty_trusted_fixed_array))");
        }
        let empty_trusted_weak_fixed_array =
            Handle::<Object>::from_handle::<TrustedWeakFixedArray>(Factory::empty_trusted_weak_fixed_array(factory));
        let _cmp = cmp_eq_impl_object::<TrustedWeakFixedArray>(
            empty_trusted_weak_fixed_array.deref_object(),
            Heap::empty_trusted_weak_fixed_array(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*empty_trusted_weak_fixed_array == heap->empty_trusted_weak_fixed_array()");
        if is_heap_object(empty_trusted_weak_fixed_array.deref_object())
            && !can_be_in_read_only_space(factory, empty_trusted_weak_fixed_array)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(empty_trusted_weak_fixed_array))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        empty_trusted_weak_fixed_array.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*empty_trusted_weak_fixed_array))"
            );
        }
        let empty_protected_fixed_array =
            Handle::<Object>::from_handle::<ProtectedFixedArray>(Factory::empty_protected_fixed_array(factory));
        let _cmp = cmp_eq_impl_object::<ProtectedFixedArray>(
            empty_protected_fixed_array.deref_object(),
            Heap::empty_protected_fixed_array(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*empty_protected_fixed_array == heap->empty_protected_fixed_array()");
        if is_heap_object(empty_protected_fixed_array.deref_object())
            && !can_be_in_read_only_space(factory, empty_protected_fixed_array)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(empty_protected_fixed_array))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        empty_protected_fixed_array.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*empty_protected_fixed_array))"
            );
        }
        let empty_protected_weak_fixed_array = Handle::<Object>::from_handle::<ProtectedWeakFixedArray>(
            Factory::empty_protected_weak_fixed_array(factory),
        );
        let _cmp = cmp_eq_impl_object::<ProtectedWeakFixedArray>(
            empty_protected_weak_fixed_array.deref_object(),
            Heap::empty_protected_weak_fixed_array(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*empty_protected_weak_fixed_array == heap->empty_protected_weak_fixed_array()");
        if is_heap_object(empty_protected_weak_fixed_array.deref_object())
            && !can_be_in_read_only_space(factory, empty_protected_weak_fixed_array)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(empty_protected_weak_fixed_array))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        empty_protected_weak_fixed_array.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*empty_protected_weak_fixed_array))"
            );
        }
        let empty_wasm_dispatch_table =
            Handle::<Object>::from_handle::<WasmDispatchTable>(Factory::empty_wasm_dispatch_table(factory));
        let _cmp = cmp_eq_impl_object::<WasmDispatchTable>(
            empty_wasm_dispatch_table.deref_object(),
            Heap::empty_wasm_dispatch_table(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*empty_wasm_dispatch_table == heap->empty_wasm_dispatch_table()");
        if is_heap_object(empty_wasm_dispatch_table.deref_object())
            && !can_be_in_read_only_space(factory, empty_wasm_dispatch_table)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(empty_wasm_dispatch_table))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        empty_wasm_dispatch_table.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*empty_wasm_dispatch_table))");
        }
        let smi_string_cache = Handle::<Object>::from_handle::<SmiStringCache>(Factory::smi_string_cache(factory));
        let _cmp = cmp_eq_impl_object::<SmiStringCache>(smi_string_cache.deref_object(), Heap::smi_string_cache(heap));
        rt::check!(_cmp, v8_fatal, c"*smi_string_cache == heap->smi_string_cache()");
        if is_heap_object(smi_string_cache.deref_object())
            && !can_be_in_read_only_space(factory, smi_string_cache)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(smi_string_cache))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(smi_string_cache.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*smi_string_cache))");
        }
        let double_string_cache =
            Handle::<Object>::from_handle::<DoubleStringCache>(Factory::double_string_cache(factory));
        let _cmp = cmp_eq_impl_object::<DoubleStringCache>(
            double_string_cache.deref_object(),
            Heap::double_string_cache(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*double_string_cache == heap->double_string_cache()");
        if is_heap_object(double_string_cache.deref_object())
            && !can_be_in_read_only_space(factory, double_string_cache)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(double_string_cache))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(double_string_cache.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*double_string_cache))");
        }
        let regexp_split_cache = Handle::<Object>::from_handle::<FixedArray>(Factory::regexp_split_cache(factory));
        let _cmp = cmp_eq_impl_object::<FixedArray>(regexp_split_cache.deref_object(), Heap::regexp_split_cache(heap));
        rt::check!(_cmp, v8_fatal, c"*regexp_split_cache == heap->regexp_split_cache()");
        if is_heap_object(regexp_split_cache.deref_object())
            && !can_be_in_read_only_space(factory, regexp_split_cache)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(regexp_split_cache))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(regexp_split_cache.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*regexp_split_cache))");
        }
        let cached_bigint_divisor = Factory::cached_bigint_divisor(factory);
        let _cmp = logging::cmp_eq_impl_object(cached_bigint_divisor.deref_object(), Heap::cached_bigint_divisor(heap));
        rt::check!(_cmp, v8_fatal, c"*cached_bigint_divisor == heap->cached_bigint_divisor()");
        if is_heap_object(cached_bigint_divisor.deref_object())
            && !can_be_in_read_only_space(factory, cached_bigint_divisor)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(cached_bigint_divisor))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(cached_bigint_divisor.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*cached_bigint_divisor))");
        }
        let next_cached_bigint_divisor = Factory::next_cached_bigint_divisor(factory);
        let _cmp = logging::cmp_eq_impl_object(
            next_cached_bigint_divisor.deref_object(),
            Heap::next_cached_bigint_divisor(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*next_cached_bigint_divisor == heap->next_cached_bigint_divisor()");
        if is_heap_object(next_cached_bigint_divisor.deref_object())
            && !can_be_in_read_only_space(factory, next_cached_bigint_divisor)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(next_cached_bigint_divisor))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        next_cached_bigint_divisor.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*next_cached_bigint_divisor))"
            );
        }
        let public_symbol_table =
            Handle::<Object>::from_handle::<RegisteredSymbolTable>(Factory::public_symbol_table(factory));
        let _cmp = cmp_eq_impl_object::<RegisteredSymbolTable>(
            public_symbol_table.deref_object(),
            Heap::public_symbol_table(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*public_symbol_table == heap->public_symbol_table()");
        if is_heap_object(public_symbol_table.deref_object())
            && !can_be_in_read_only_space(factory, public_symbol_table)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(public_symbol_table))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(public_symbol_table.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*public_symbol_table))");
        }
        let api_symbol_table =
            Handle::<Object>::from_handle::<RegisteredSymbolTable>(Factory::api_symbol_table(factory));
        let _cmp =
            cmp_eq_impl_object::<RegisteredSymbolTable>(api_symbol_table.deref_object(), Heap::api_symbol_table(heap));
        rt::check!(_cmp, v8_fatal, c"*api_symbol_table == heap->api_symbol_table()");
        if is_heap_object(api_symbol_table.deref_object())
            && !can_be_in_read_only_space(factory, api_symbol_table)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(api_symbol_table))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(api_symbol_table.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*api_symbol_table))");
        }
        let api_private_symbol_table =
            Handle::<Object>::from_handle::<RegisteredSymbolTable>(Factory::api_private_symbol_table(factory));
        let _cmp = cmp_eq_impl_object::<RegisteredSymbolTable>(
            api_private_symbol_table.deref_object(),
            Heap::api_private_symbol_table(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*api_private_symbol_table == heap->api_private_symbol_table()");
        if is_heap_object(api_private_symbol_table.deref_object())
            && !can_be_in_read_only_space(factory, api_private_symbol_table)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(api_private_symbol_table))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(api_private_symbol_table.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*api_private_symbol_table))");
        }
        let script_list = Handle::<Object>::from_handle::<WeakArrayList>(Factory::script_list(factory));
        let _cmp = cmp_eq_impl_object::<WeakArrayList>(script_list.deref_object(), Heap::script_list(heap));
        rt::check!(_cmp, v8_fatal, c"*script_list == heap->script_list()");
        if is_heap_object(script_list.deref_object())
            && !can_be_in_read_only_space(factory, script_list)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(script_list))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(script_list.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*script_list))");
        }
        let materialized_objects = Handle::<Object>::from_handle::<FixedArray>(Factory::materialized_objects(factory));
        let _cmp =
            cmp_eq_impl_object::<FixedArray>(materialized_objects.deref_object(), Heap::materialized_objects(heap));
        rt::check!(_cmp, v8_fatal, c"*materialized_objects == heap->materialized_objects()");
        if is_heap_object(materialized_objects.deref_object())
            && !can_be_in_read_only_space(factory, materialized_objects)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(materialized_objects))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(materialized_objects.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*materialized_objects))");
        }
        let detached_contexts = Handle::<Object>::from_handle::<WeakArrayList>(Factory::detached_contexts(factory));
        let _cmp = cmp_eq_impl_object::<WeakArrayList>(detached_contexts.deref_object(), Heap::detached_contexts(heap));
        rt::check!(_cmp, v8_fatal, c"*detached_contexts == heap->detached_contexts()");
        if is_heap_object(detached_contexts.deref_object())
            && !can_be_in_read_only_space(factory, detached_contexts)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(detached_contexts))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(detached_contexts.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*detached_contexts))");
        }
        let feedback_vectors_for_profiling_tools = Factory::feedback_vectors_for_profiling_tools(factory);
        let _cmp = logging::cmp_eq_impl_object(
            feedback_vectors_for_profiling_tools.deref_object(),
            Heap::feedback_vectors_for_profiling_tools(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*feedback_vectors_for_profiling_tools == heap->feedback_vectors_for_profiling_tools()"
        );
        if is_heap_object(feedback_vectors_for_profiling_tools.deref_object())
            && !can_be_in_read_only_space(factory, feedback_vectors_for_profiling_tools)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(feedback_vectors_for_profiling_tools))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        feedback_vectors_for_profiling_tools.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*feedback_vectors_for_profiling_tools))"
            );
        }
        let serialized_objects = Handle::<Object>::from_handle::<HeapObject>(Factory::serialized_objects(factory));
        let _cmp = cmp_eq_impl_heap_object_object(serialized_objects.deref_object(), Heap::serialized_objects(heap));
        rt::check!(_cmp, v8_fatal, c"*serialized_objects == heap->serialized_objects()");
        if is_heap_object(serialized_objects.deref_object())
            && !can_be_in_read_only_space(factory, serialized_objects)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(serialized_objects))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(serialized_objects.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*serialized_objects))");
        }
        let serialized_global_proxy_sizes =
            Handle::<Object>::from_handle::<FixedArray>(Factory::serialized_global_proxy_sizes(factory));
        let _cmp = cmp_eq_impl_object::<FixedArray>(
            serialized_global_proxy_sizes.deref_object(),
            Heap::serialized_global_proxy_sizes(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*serialized_global_proxy_sizes == heap->serialized_global_proxy_sizes()");
        if is_heap_object(serialized_global_proxy_sizes.deref_object())
            && !can_be_in_read_only_space(factory, serialized_global_proxy_sizes)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(serialized_global_proxy_sizes))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        serialized_global_proxy_sizes.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*serialized_global_proxy_sizes))"
            );
        }
        let message_listeners = Handle::<Object>::from_handle::<ArrayList>(Factory::message_listeners(factory));
        let _cmp = cmp_eq_impl_object::<ArrayList>(message_listeners.deref_object(), Heap::message_listeners(heap));
        rt::check!(_cmp, v8_fatal, c"*message_listeners == heap->message_listeners()");
        if is_heap_object(message_listeners.deref_object())
            && !can_be_in_read_only_space(factory, message_listeners)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(message_listeners))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(message_listeners.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*message_listeners))");
        }
        let current_microtask = Handle::<Object>::from_handle::<HeapObject>(Factory::current_microtask(factory));
        let _cmp = cmp_eq_impl_heap_object_object(current_microtask.deref_object(), Heap::current_microtask(heap));
        rt::check!(_cmp, v8_fatal, c"*current_microtask == heap->current_microtask()");
        if is_heap_object(current_microtask.deref_object())
            && !can_be_in_read_only_space(factory, current_microtask)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(current_microtask))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(current_microtask.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*current_microtask))");
        }
        let weak_refs_keep_during_job =
            Handle::<Object>::from_handle::<HeapObject>(Factory::weak_refs_keep_during_job(factory));
        let _cmp = cmp_eq_impl_heap_object_object(
            weak_refs_keep_during_job.deref_object(),
            Heap::weak_refs_keep_during_job(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*weak_refs_keep_during_job == heap->weak_refs_keep_during_job()");
        if is_heap_object(weak_refs_keep_during_job.deref_object())
            && !can_be_in_read_only_space(factory, weak_refs_keep_during_job)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(weak_refs_keep_during_job))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        weak_refs_keep_during_job.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*weak_refs_keep_during_job))");
        }
        let functions_marked_for_manual_optimization = Factory::functions_marked_for_manual_optimization(factory);
        let _cmp = logging::cmp_eq_impl_object(
            functions_marked_for_manual_optimization.deref_object(),
            Heap::functions_marked_for_manual_optimization(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*functions_marked_for_manual_optimization == heap->functions_marked_for_manual_optimization()"
        );
        if is_heap_object(functions_marked_for_manual_optimization.deref_object())
            && !can_be_in_read_only_space(factory, functions_marked_for_manual_optimization)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(functions_marked_for_manual_optimization))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        functions_marked_for_manual_optimization.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*functions_marked_for_manual_optimization))"
            );
        }
        let functions_marked_for_disabled_eager_inlining =
            Factory::functions_marked_for_disabled_eager_inlining(factory);
        let _cmp = logging::cmp_eq_impl_object(
            functions_marked_for_disabled_eager_inlining.deref_object(),
            Heap::functions_marked_for_disabled_eager_inlining(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*functions_marked_for_disabled_eager_inlining == heap->functions_marked_for_disabled_eager_inlining()"
        );
        if is_heap_object(functions_marked_for_disabled_eager_inlining.deref_object())
            && !can_be_in_read_only_space(factory, functions_marked_for_disabled_eager_inlining)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(functions_marked_for_disabled_eager_inlining))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        functions_marked_for_disabled_eager_inlining.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*functions_marked_for_disabled_eager_inlining))"
            );
        }
        let basic_block_profiling_data =
            Handle::<Object>::from_handle::<ArrayList>(Factory::basic_block_profiling_data(factory));
        let _cmp = cmp_eq_impl_object::<ArrayList>(
            basic_block_profiling_data.deref_object(),
            Heap::basic_block_profiling_data(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*basic_block_profiling_data == heap->basic_block_profiling_data()");
        if is_heap_object(basic_block_profiling_data.deref_object())
            && !can_be_in_read_only_space(factory, basic_block_profiling_data)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(basic_block_profiling_data))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        basic_block_profiling_data.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*basic_block_profiling_data))"
            );
        }
        let shared_wasm_memories =
            Handle::<Object>::from_handle::<WeakArrayList>(Factory::shared_wasm_memories(factory));
        let _cmp =
            cmp_eq_impl_object::<WeakArrayList>(shared_wasm_memories.deref_object(), Heap::shared_wasm_memories(heap));
        rt::check!(_cmp, v8_fatal, c"*shared_wasm_memories == heap->shared_wasm_memories()");
        if is_heap_object(shared_wasm_memories.deref_object())
            && !can_be_in_read_only_space(factory, shared_wasm_memories)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(shared_wasm_memories))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(shared_wasm_memories.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*shared_wasm_memories))");
        }
        let locals_block_list_cache =
            Handle::<Object>::from_handle::<HeapObject>(Factory::locals_block_list_cache(factory));
        let _cmp =
            cmp_eq_impl_heap_object_object(locals_block_list_cache.deref_object(), Heap::locals_block_list_cache(heap));
        rt::check!(_cmp, v8_fatal, c"*locals_block_list_cache == heap->locals_block_list_cache()");
        if is_heap_object(locals_block_list_cache.deref_object())
            && !can_be_in_read_only_space(factory, locals_block_list_cache)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(locals_block_list_cache))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(locals_block_list_cache.deref_object())
                        .base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*locals_block_list_cache))");
        }
        let js_to_wasm_wrappers =
            Handle::<Object>::from_handle::<ProtectedWeakFixedArray>(Factory::js_to_wasm_wrappers(factory));
        let _cmp = cmp_eq_impl_object::<ProtectedWeakFixedArray>(
            js_to_wasm_wrappers.deref_object(),
            Heap::js_to_wasm_wrappers(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*js_to_wasm_wrappers == heap->js_to_wasm_wrappers()");
        if is_heap_object(js_to_wasm_wrappers.deref_object())
            && !can_be_in_read_only_space(factory, js_to_wasm_wrappers)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(js_to_wasm_wrappers))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(js_to_wasm_wrappers.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*js_to_wasm_wrappers))");
        }
        let wasm_canonical_rtts =
            Handle::<Object>::from_handle::<WeakFixedArray>(Factory::wasm_canonical_rtts(factory));
        let _cmp =
            cmp_eq_impl_object::<WeakFixedArray>(wasm_canonical_rtts.deref_object(), Heap::wasm_canonical_rtts(heap));
        rt::check!(_cmp, v8_fatal, c"*wasm_canonical_rtts == heap->wasm_canonical_rtts()");
        if is_heap_object(wasm_canonical_rtts.deref_object())
            && !can_be_in_read_only_space(factory, wasm_canonical_rtts)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(wasm_canonical_rtts))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(wasm_canonical_rtts.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*wasm_canonical_rtts))");
        }
        let wasm_shared_canonical_rtts =
            Handle::<Object>::from_handle::<WeakFixedArray>(Factory::wasm_shared_canonical_rtts(factory));
        let _cmp = cmp_eq_impl_object::<WeakFixedArray>(
            wasm_shared_canonical_rtts.deref_object(),
            Heap::wasm_shared_canonical_rtts(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*wasm_shared_canonical_rtts == heap->wasm_shared_canonical_rtts()");
        if is_heap_object(wasm_shared_canonical_rtts.deref_object())
            && !can_be_in_read_only_space(factory, wasm_shared_canonical_rtts)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(wasm_shared_canonical_rtts))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        wasm_shared_canonical_rtts.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*wasm_shared_canonical_rtts))"
            );
        }
        let error_stack_getter_fun_template =
            Handle::<Object>::from_handle::<FunctionTemplateInfo>(Factory::error_stack_getter_fun_template(factory));
        let _cmp = cmp_eq_impl_object::<FunctionTemplateInfo>(
            error_stack_getter_fun_template.deref_object(),
            Heap::error_stack_getter_fun_template(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*error_stack_getter_fun_template == heap->error_stack_getter_fun_template()");
        if is_heap_object(error_stack_getter_fun_template.deref_object())
            && !can_be_in_read_only_space(factory, error_stack_getter_fun_template)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(error_stack_getter_fun_template))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        error_stack_getter_fun_template.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*error_stack_getter_fun_template))"
            );
        }
        let error_stack_setter_fun_template =
            Handle::<Object>::from_handle::<FunctionTemplateInfo>(Factory::error_stack_setter_fun_template(factory));
        let _cmp = cmp_eq_impl_object::<FunctionTemplateInfo>(
            error_stack_setter_fun_template.deref_object(),
            Heap::error_stack_setter_fun_template(heap),
        );
        rt::check!(_cmp, v8_fatal, c"*error_stack_setter_fun_template == heap->error_stack_setter_fun_template()");
        if is_heap_object(error_stack_setter_fun_template.deref_object())
            && !can_be_in_read_only_space(factory, error_stack_setter_fun_template)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(error_stack_setter_fun_template))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        error_stack_setter_fun_template.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*error_stack_setter_fun_template))"
            );
        }
        let last_script_id = Handle::<Object>::from_handle::<Smi>(Factory::last_script_id(factory));
        let _cmp = cmp_eq_impl_smi(last_script_id.deref_object(), Heap::last_script_id(heap));
        rt::check!(_cmp, v8_fatal, c"*last_script_id == heap->last_script_id()");
        if is_heap_object(last_script_id.deref_object())
            && !can_be_in_read_only_space(factory, last_script_id)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(last_script_id))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(last_script_id.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*last_script_id))");
        }
        let last_debugging_id = Handle::<Object>::from_handle::<Smi>(Factory::last_debugging_id(factory));
        let _cmp = cmp_eq_impl_smi(last_debugging_id.deref_object(), Heap::last_debugging_id(heap));
        rt::check!(_cmp, v8_fatal, c"*last_debugging_id == heap->last_debugging_id()");
        if is_heap_object(last_debugging_id.deref_object())
            && !can_be_in_read_only_space(factory, last_debugging_id)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(last_debugging_id))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(last_debugging_id.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*last_debugging_id))");
        }
        let last_stack_trace_id = Handle::<Object>::from_handle::<Smi>(Factory::last_stack_trace_id(factory));
        let _cmp = cmp_eq_impl_smi(last_stack_trace_id.deref_object(), Heap::last_stack_trace_id(heap));
        rt::check!(_cmp, v8_fatal, c"*last_stack_trace_id == heap->last_stack_trace_id()");
        if is_heap_object(last_stack_trace_id.deref_object())
            && !can_be_in_read_only_space(factory, last_stack_trace_id)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(last_stack_trace_id))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(last_stack_trace_id.deref_object()).base,
                )),
            );
            rt::check!(_cmp, v8_fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*last_stack_trace_id))");
        }
        let next_template_serial_number =
            Handle::<Object>::from_handle::<Smi>(Factory::next_template_serial_number(factory));
        let _cmp = cmp_eq_impl_smi(next_template_serial_number.deref_object(), Heap::next_template_serial_number(heap));
        rt::check!(_cmp, v8_fatal, c"*next_template_serial_number == heap->next_template_serial_number()");
        if is_heap_object(next_template_serial_number.deref_object())
            && !can_be_in_read_only_space(factory, next_template_serial_number)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(next_template_serial_number))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        next_template_serial_number.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*next_template_serial_number))"
            );
        }
        let construct_stub_create_deopt_pc_offset =
            Handle::<Object>::from_handle::<Smi>(Factory::construct_stub_create_deopt_pc_offset(factory));
        let _cmp = cmp_eq_impl_smi(
            construct_stub_create_deopt_pc_offset.deref_object(),
            Heap::construct_stub_create_deopt_pc_offset(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*construct_stub_create_deopt_pc_offset == heap->construct_stub_create_deopt_pc_offset()"
        );
        if is_heap_object(construct_stub_create_deopt_pc_offset.deref_object())
            && !can_be_in_read_only_space(factory, construct_stub_create_deopt_pc_offset)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(construct_stub_create_deopt_pc_offset))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        construct_stub_create_deopt_pc_offset.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*construct_stub_create_deopt_pc_offset))"
            );
        }
        let construct_stub_invoke_deopt_pc_offset =
            Handle::<Object>::from_handle::<Smi>(Factory::construct_stub_invoke_deopt_pc_offset(factory));
        let _cmp = cmp_eq_impl_smi(
            construct_stub_invoke_deopt_pc_offset.deref_object(),
            Heap::construct_stub_invoke_deopt_pc_offset(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*construct_stub_invoke_deopt_pc_offset == heap->construct_stub_invoke_deopt_pc_offset()"
        );
        if is_heap_object(construct_stub_invoke_deopt_pc_offset.deref_object())
            && !can_be_in_read_only_space(factory, construct_stub_invoke_deopt_pc_offset)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(construct_stub_invoke_deopt_pc_offset))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        construct_stub_invoke_deopt_pc_offset.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*construct_stub_invoke_deopt_pc_offset))"
            );
        }
        let deopt_pc_offset_after_adapt_shadow_stack =
            Handle::<Object>::from_handle::<Smi>(Factory::deopt_pc_offset_after_adapt_shadow_stack(factory));
        let _cmp = cmp_eq_impl_smi(
            deopt_pc_offset_after_adapt_shadow_stack.deref_object(),
            Heap::deopt_pc_offset_after_adapt_shadow_stack(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*deopt_pc_offset_after_adapt_shadow_stack == heap->deopt_pc_offset_after_adapt_shadow_stack()"
        );
        if is_heap_object(deopt_pc_offset_after_adapt_shadow_stack.deref_object())
            && !can_be_in_read_only_space(factory, deopt_pc_offset_after_adapt_shadow_stack)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(deopt_pc_offset_after_adapt_shadow_stack))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        deopt_pc_offset_after_adapt_shadow_stack.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*deopt_pc_offset_after_adapt_shadow_stack))"
            );
        }
        let interpreter_entry_return_pc_offset =
            Handle::<Object>::from_handle::<Smi>(Factory::interpreter_entry_return_pc_offset(factory));
        let _cmp = cmp_eq_impl_smi(
            interpreter_entry_return_pc_offset.deref_object(),
            Heap::interpreter_entry_return_pc_offset(heap),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"*interpreter_entry_return_pc_offset == heap->interpreter_entry_return_pc_offset()"
        );
        if is_heap_object(interpreter_entry_return_pc_offset.deref_object())
            && !can_be_in_read_only_space(factory, interpreter_entry_return_pc_offset)
            && !is_uninitialized_hole(DirectHandle::<Object>::from_handle(interpreter_entry_return_pc_offset))
        {
            let _cmp = cmp_ne_impl_allocation_space(
                AllocationSpace::RO_SPACE,
                get_space_from_object(TaggedObject::from_tagged_impl(
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(
                        interpreter_entry_return_pc_offset.deref_object(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*interpreter_entry_return_pc_offset))"
            );
        }
    }
}

pub static ROOTS_TEST_TEST_HEAP_ROOTS_NOT_READ_ONLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_roots_test_test_heap_roots_not_read_only_test_test_info() {
    *ROOTS_TEST_TEST_HEAP_ROOTS_NOT_READ_ONLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRootsTestTestHeapRootsNotReadOnlyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RootsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestHeapRootsNotReadOnly".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/roots-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/roots-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/roots-unittest.cc".as_ptr(),
                105,
            ),
            UniquePtrRootsTestTestHeapRootsNotReadOnlyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RootsTestTestHeapRootsNotReadOnlyTest>>(TestFactoryImplVtable::<RootsTestTestHeapRootsNotReadOnlyTest>::new_roots_test_test_heap_roots_not_read_only_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RootsTestTestHeapRootsNotReadOnlyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ROOTS_TEST_TEST_HEAP_ROOTS_NOT_READ_ONLY_TEST_VTABLE.0.0.slots as *const rt::Table;
        // The following tests check that all the roots accessible via public Heap
        // accessors are not in RO_SPACE (with some exceptions, see
        // can_be_in_read_only_space).
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsTestTestHeapRootsNotReadOnlyTestVtable {
    pub destroy: unsafe fn(*mut RootsTestTestHeapRootsNotReadOnlyTest),
    pub delete: unsafe fn(*mut RootsTestTestHeapRootsNotReadOnlyTest),
    pub set_up: unsafe fn(*mut RootsTestTestHeapRootsNotReadOnlyTest),
    pub tear_down: unsafe fn(*mut RootsTestTestHeapRootsNotReadOnlyTest),
    pub test_body: unsafe fn(*mut RootsTestTestHeapRootsNotReadOnlyTest),
    pub setup: unsafe fn(*mut RootsTestTestHeapRootsNotReadOnlyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ROOTS_TEST_TEST_HEAP_ROOTS_NOT_READ_ONLY_TEST_VTABLE: rt::Const<(
    rt::VTable<RootsTestTestHeapRootsNotReadOnlyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RootsTestTestHeapRootsNotReadOnlyTestVtable {
        destroy: RootsTestTestHeapRootsNotReadOnlyTest::destroy,
        delete: |p0| unsafe {
            RootsTestTestHeapRootsNotReadOnlyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RootsTestTestHeapRootsNotReadOnlyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsTestTestHeapNumberListTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RootsTestTestHeapNumberListTest {
    pub unsafe fn test_body(this: *mut Self) {
        let roots = ReadOnlyRoots::from_isolate(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        ));
        let mut pos = RootIndex::FirstReadOnlyRoot;
        while pos as u16 <= RootIndex::LastReadOnlyRoot as u16 {
            'next: {
                if matches!(pos, RootIndex::WasmNull) {
                    break 'next;
                }
                let obj = roots.object_at(pos);
                let in_nr_range = pos as u16 >= RootIndex::FirstHeapNumberRoot as u16
                    && pos as u16 <= RootIndex::LastHeapNumberRoot as u16;
                check_eq_4!(is_heap_number(obj), in_nr_range, c"IsHeapNumber(obj) == in_nr_range");
            }
            inc(&raw mut pos);
        }
    }
}

pub static ROOTS_TEST_TEST_HEAP_NUMBER_LIST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_roots_test_test_heap_number_list_test_test_info() {
    *ROOTS_TEST_TEST_HEAP_NUMBER_LIST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRootsTestTestHeapNumberListTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RootsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestHeapNumberList".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/roots-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    112,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/roots-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/roots-unittest.cc".as_ptr(),
                112,
            ),
            UniquePtrRootsTestTestHeapNumberListTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RootsTestTestHeapNumberListTest>>(
                    TestFactoryImplVtable::<RootsTestTestHeapNumberListTest>::new_roots_test_test_heap_number_list_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RootsTestTestHeapNumberListTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ROOTS_TEST_TEST_HEAP_NUMBER_LIST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsTestTestHeapNumberListTestVtable {
    pub destroy: unsafe fn(*mut RootsTestTestHeapNumberListTest),
    pub delete: unsafe fn(*mut RootsTestTestHeapNumberListTest),
    pub set_up: unsafe fn(*mut RootsTestTestHeapNumberListTest),
    pub tear_down: unsafe fn(*mut RootsTestTestHeapNumberListTest),
    pub test_body: unsafe fn(*mut RootsTestTestHeapNumberListTest),
    pub setup: unsafe fn(*mut RootsTestTestHeapNumberListTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ROOTS_TEST_TEST_HEAP_NUMBER_LIST_TEST_VTABLE: rt::Const<(
    rt::VTable<RootsTestTestHeapNumberListTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RootsTestTestHeapNumberListTestVtable {
        destroy: RootsTestTestHeapNumberListTest::destroy,
        delete: |p0| unsafe {
            RootsTestTestHeapNumberListTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RootsTestTestHeapNumberListTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
