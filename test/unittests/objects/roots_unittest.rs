// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/roots-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_181a, unique_ptr_4119, unique_ptr_4318};
use crate::lib::string::string;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, V8_Fatal, base_CmpEQImpl_T_T_424_cba87, base_CmpEQImpl_Tagged_Object_ref_T_424_497c1,
    base_CmpNEImpl_T_T_425_954ef,
};
use crate::src::common::globals::{AllocationSpace, RO_SPACE};
use crate::src::copies::base::logging::{CmpEQImpl_5af9, CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref, CmpEQImpl_ee2b};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::Cast_HeapObject_Object_Tagged;
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, ProtectedFixedArray, ProtectedWeakFixedArray, TrustedFixedArray, TrustedWeakFixedArray,
    WeakArrayList, WeakFixedArray,
};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::hash_table::RegisteredSymbolTable;
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorInfo, IsFunctionTemplateInfo, IsFunctionTemplateRareData, IsHeapNumber, IsSharedFunctionInfo,
    IsTrustedObject,
};
use crate::src::objects::number_string_cache::{DoubleStringCache, SmiStringCache};
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::roots::roots::{ReadOnlyRoots, op_inc, root_index};
use crate::src::wasm::wasm_objects::WasmDispatchTable;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_d221;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_06a64;
use crate::test_::unittests::test_utils::{
    WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolate, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn GetSpaceFromObject(object: Tagged_Object) -> AllocationSpace {
    let chunk =
        MemoryChunk::FromHeapObject_HeapObject(Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug()));
    if MemoryChunk::InReadOnlySpace(chunk) {
        return RO_SPACE;
    }
    BaseSpace::identity(BasePage::owner(MemoryChunk::Metadata(chunk)))
}

/// The following tests check that all the roots accessible via ReadOnlyRoots are
/// in RO_SPACE.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsTest_TestReadOnlyRoots_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsTest_TestReadOnlyRoots_Test_vtable {
    pub destroy: unsafe fn(*mut RootsTest_TestReadOnlyRoots_Test),
    pub delete: unsafe fn(*mut RootsTest_TestReadOnlyRoots_Test),
    pub SetUp: unsafe fn(*mut RootsTest_TestReadOnlyRoots_Test),
    pub TearDown: unsafe fn(*mut RootsTest_TestReadOnlyRoots_Test),
    pub TestBody: unsafe fn(*mut RootsTest_TestReadOnlyRoots_Test),
    pub Setup: unsafe fn(*mut RootsTest_TestReadOnlyRoots_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RootsTest_TestReadOnlyRoots_Test_VTABLE: rt::Const<(rt::VTable<RootsTest_TestReadOnlyRoots_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RootsTest_TestReadOnlyRoots_Test_vtable {
            destroy: RootsTest_TestReadOnlyRoots_Test::dtor,
            delete: |p0| unsafe {
                RootsTest_TestReadOnlyRoots_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: RootsTest_TestReadOnlyRoots_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl RootsTest_TestReadOnlyRoots_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RootsTest_TestReadOnlyRoots_Test_VTABLE.0.0.slots as *const rt::Table;
        // The following tests check that all the roots accessible via ReadOnlyRoots are
        // in RO_SPACE.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let roots =
            ReadOnlyRoots::new_Isolate_ptr(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        let undefined_value = roots.undefined_value().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(undefined_value.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(undefined_value)");
        let the_hole_value = roots.the_hole_value().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(the_hole_value.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(the_hole_value)");
        let null_value = roots.null_value().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(null_value.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(null_value)");
        let true_value = roots.true_value().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(true_value.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(true_value)");
        let false_value = roots.false_value().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(false_value.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(false_value)");
        let empty_string = roots.empty_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_string)");
        let prototype_string = roots.prototype_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(prototype_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(prototype_string)");
        let name_string = roots.name_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(name_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(name_string)");
        let length_string = roots.length_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(length_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(length_string)");
        let byte_array_map = roots.byte_array_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(byte_array_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(byte_array_map)");
        let fixed_array_map = roots.fixed_array_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(fixed_array_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(fixed_array_map)");
        let fixed_cow_array_map = roots.fixed_cow_array_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(fixed_cow_array_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(fixed_cow_array_map)");
        let fixed_double_array_map = roots.fixed_double_array_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(fixed_double_array_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(fixed_double_array_map)");
        let hash_table_map = roots.hash_table_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(hash_table_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(hash_table_map)");
        let symbol_map = roots.symbol_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(symbol_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(symbol_map)");
        let seq_one_byte_string_map = roots.seq_one_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(seq_one_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(seq_one_byte_string_map)");
        let internalized_one_byte_string_map = roots.internalized_one_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(internalized_one_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(internalized_one_byte_string_map)");
        let shared_function_info_map = roots.shared_function_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(shared_function_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(shared_function_info_map)");
        let cell_map = roots.cell_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(cell_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(cell_map)");
        let global_property_cell_map = roots.global_property_cell_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(global_property_cell_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(global_property_cell_map)");
        let heap_number_map = roots.heap_number_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(heap_number_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(heap_number_map)");
        let transition_array_map = roots.transition_array_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(transition_array_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(transition_array_map)");
        let property_array_map = roots.property_array_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(property_array_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(property_array_map)");
        let weak_fixed_array_map = roots.weak_fixed_array_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(weak_fixed_array_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(weak_fixed_array_map)");
        let empty_enum_cache = roots.empty_enum_cache().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_enum_cache.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_enum_cache)");
        let empty_scope_info = roots.empty_scope_info().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_scope_info.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_scope_info)");
        let empty_property_array = roots.empty_property_array().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_property_array.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_property_array)");
        let empty_fixed_array = roots.empty_fixed_array().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_fixed_array.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_fixed_array)");
        let empty_descriptor_array = roots.empty_descriptor_array().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_descriptor_array.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_descriptor_array)");
        let empty_weak_array_list = roots.empty_weak_array_list().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_weak_array_list.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_weak_array_list)");
        let invalid_prototype_validity_cell = roots.invalid_prototype_validity_cell().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(invalid_prototype_validity_cell.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(invalid_prototype_validity_cell)");
        let many_closures_cell = roots.many_closures_cell().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(many_closures_cell.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(many_closures_cell)");
        let arguments_marker = roots.arguments_marker().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(arguments_marker.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(arguments_marker)");
        let exception = roots.exception().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(exception.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(exception)");
        let hash_table_hole_value = roots.hash_table_hole_value().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(hash_table_hole_value.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(hash_table_hole_value)");
        let optimized_out = roots.optimized_out().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(optimized_out.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(optimized_out)");
        let promise_hole_value = roots.promise_hole_value().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(promise_hole_value.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(promise_hole_value)");
        let property_cell_hole_value = roots.property_cell_hole_value().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(property_cell_hole_value.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(property_cell_hole_value)");
        let stale_register = roots.stale_register().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(stale_register.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(stale_register)");
        let termination_exception = roots.termination_exception().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(termination_exception.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(termination_exception)");
        let tdz_hole_value = roots.tdz_hole_value().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(tdz_hole_value.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(tdz_hole_value)");
        let uninitialized_value = roots.uninitialized_value().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(uninitialized_value.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(uninitialized_value)");
        let meta_map = roots.meta_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(meta_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(meta_map)");
        let weak_homomorphic_fixed_array_map = roots.weak_homomorphic_fixed_array_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(weak_homomorphic_fixed_array_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(weak_homomorphic_fixed_array_map)");
        let free_space_map = roots.free_space_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(free_space_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(free_space_map)");
        let one_pointer_filler_map = roots.one_pointer_filler_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(one_pointer_filler_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(one_pointer_filler_map)");
        let two_pointer_filler_map = roots.two_pointer_filler_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(two_pointer_filler_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(two_pointer_filler_map)");
        let accessor_info_map = roots.accessor_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(accessor_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(accessor_info_map)");
        let array_list_map = roots.array_list_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(array_list_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(array_list_map)");
        let bigint_map = roots.bigint_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(bigint_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(bigint_map)");
        let closure_feedback_cell_array_map = roots.closure_feedback_cell_array_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(closure_feedback_cell_array_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(closure_feedback_cell_array_map)");
        let context_cell_map = roots.context_cell_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(context_cell_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(context_cell_map)");
        let coverage_info_map = roots.coverage_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(coverage_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(coverage_info_map)");
        let dictionary_template_info_map = roots.dictionary_template_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dictionary_template_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dictionary_template_info_map)");
        let double_string_cache_map = roots.double_string_cache_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(double_string_cache_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(double_string_cache_map)");
        let feedback_metadata_map = roots.feedback_metadata_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(feedback_metadata_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(feedback_metadata_map)");
        let feedback_vector_map = roots.feedback_vector_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(feedback_vector_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(feedback_vector_map)");
        let foreign_map = roots.foreign_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(foreign_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(foreign_map)");
        let hash_seed_wrapper_map = roots.hash_seed_wrapper_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(hash_seed_wrapper_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(hash_seed_wrapper_map)");
        let function_template_info_map = roots.function_template_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(function_template_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(function_template_info_map)");
        let global_dictionary_map = roots.global_dictionary_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(global_dictionary_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(global_dictionary_map)");
        let interceptor_info_map = roots.interceptor_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(interceptor_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(interceptor_info_map)");
        let many_closures_cell_map = roots.many_closures_cell_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(many_closures_cell_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(many_closures_cell_map)");
        let mega_dom_handler_map = roots.mega_dom_handler_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(mega_dom_handler_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(mega_dom_handler_map)");
        let module_info_map = roots.module_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(module_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(module_info_map)");
        let name_dictionary_map = roots.name_dictionary_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(name_dictionary_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(name_dictionary_map)");
        let name_to_index_hash_table_map = roots.name_to_index_hash_table_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(name_to_index_hash_table_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(name_to_index_hash_table_map)");
        let no_closures_cell_map = roots.no_closures_cell_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(no_closures_cell_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(no_closures_cell_map)");
        let number_dictionary_map = roots.number_dictionary_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(number_dictionary_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(number_dictionary_map)");
        let object_boilerplate_description_map = roots.object_boilerplate_description_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(object_boilerplate_description_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(object_boilerplate_description_map)");
        let object_template_info_map = roots.object_template_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(object_template_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(object_template_info_map)");
        let one_closure_cell_map = roots.one_closure_cell_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(one_closure_cell_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(one_closure_cell_map)");
        let ordered_hash_map_map = roots.ordered_hash_map_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ordered_hash_map_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ordered_hash_map_map)");
        let ordered_hash_set_map = roots.ordered_hash_set_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ordered_hash_set_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ordered_hash_set_map)");
        let ordered_name_dictionary_map = roots.ordered_name_dictionary_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ordered_name_dictionary_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ordered_name_dictionary_map)");
        let preparse_data_map = roots.preparse_data_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(preparse_data_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(preparse_data_map)");
        let regexp_match_info_map = roots.regexp_match_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(regexp_match_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(regexp_match_info_map)");
        let registered_symbol_table_map = roots.registered_symbol_table_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(registered_symbol_table_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(registered_symbol_table_map)");
        let scope_info_map = roots.scope_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(scope_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(scope_info_map)");
        let script_context_table_map = roots.script_context_table_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(script_context_table_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(script_context_table_map)");
        let sloppy_arguments_elements_map = roots.sloppy_arguments_elements_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(sloppy_arguments_elements_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(sloppy_arguments_elements_map)");
        let simple_name_dictionary_map = roots.simple_name_dictionary_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(simple_name_dictionary_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(simple_name_dictionary_map)");
        let simple_number_dictionary_map = roots.simple_number_dictionary_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(simple_number_dictionary_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(simple_number_dictionary_map)");
        let small_ordered_hash_map_map = roots.small_ordered_hash_map_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(small_ordered_hash_map_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(small_ordered_hash_map_map)");
        let small_ordered_hash_set_map = roots.small_ordered_hash_set_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(small_ordered_hash_set_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(small_ordered_hash_set_map)");
        let small_ordered_name_dictionary_map = roots.small_ordered_name_dictionary_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(small_ordered_name_dictionary_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(small_ordered_name_dictionary_map)");
        let source_text_module_map = roots.source_text_module_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(source_text_module_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(source_text_module_map)");
        let swiss_name_dictionary_map = roots.swiss_name_dictionary_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(swiss_name_dictionary_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(swiss_name_dictionary_map)");
        let synthetic_module_map = roots.synthetic_module_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(synthetic_module_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(synthetic_module_map)");
        let wasm_func_ref_map = roots.wasm_func_ref_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_func_ref_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_func_ref_map)");
        let wasm_null_map = roots.wasm_null_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_null_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_null_map)");
        let wasm_resume_data_map = roots.wasm_resume_data_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_resume_data_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_resume_data_map)");
        let wasm_continuation_object_map = roots.wasm_continuation_object_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_continuation_object_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_continuation_object_map)");
        let wasm_stack_object_map = roots.wasm_stack_object_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_stack_object_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_stack_object_map)");
        let wasm_type_info_map = roots.wasm_type_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_type_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_type_info_map)");
        let weak_array_list_map = roots.weak_array_list_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(weak_array_list_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(weak_array_list_map)");
        let ephemeron_hash_table_map = roots.ephemeron_hash_table_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ephemeron_hash_table_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ephemeron_hash_table_map)");
        let embedder_data_array_map = roots.embedder_data_array_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(embedder_data_array_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(embedder_data_array_map)");
        let weak_cell_map = roots.weak_cell_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(weak_cell_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(weak_cell_map)");
        let uninitialized_heap_number_map = roots.uninitialized_heap_number_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(uninitialized_heap_number_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(uninitialized_heap_number_map)");
        let atom_regexp_data_map = roots.atom_regexp_data_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(atom_regexp_data_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(atom_regexp_data_map)");
        let code_map = roots.code_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(code_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(code_map)");
        let debug_info_map = roots.debug_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(debug_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(debug_info_map)");
        let instruction_stream_map = roots.instruction_stream_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(instruction_stream_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(instruction_stream_map)");
        let interpreter_data_map = roots.interpreter_data_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(interpreter_data_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(interpreter_data_map)");
        let ir_regexp_data_map = roots.ir_regexp_data_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ir_regexp_data_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ir_regexp_data_map)");
        let protected_fixed_array_map = roots.protected_fixed_array_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(protected_fixed_array_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(protected_fixed_array_map)");
        let protected_weak_fixed_array_map = roots.protected_weak_fixed_array_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(protected_weak_fixed_array_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(protected_weak_fixed_array_map)");
        let regexp_data_map = roots.regexp_data_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(regexp_data_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(regexp_data_map)");
        let shared_function_info_wrapper_map = roots.shared_function_info_wrapper_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(shared_function_info_wrapper_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(shared_function_info_wrapper_map)");
        let trusted_foreign_map = roots.trusted_foreign_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(trusted_foreign_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(trusted_foreign_map)");
        let trusted_weak_fixed_array_map = roots.trusted_weak_fixed_array_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(trusted_weak_fixed_array_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(trusted_weak_fixed_array_map)");
        let wasm_capi_function_data_map = roots.wasm_capi_function_data_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_capi_function_data_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_capi_function_data_map)");
        let wasm_dispatch_table_map = roots.wasm_dispatch_table_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_dispatch_table_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_dispatch_table_map)");
        let wasm_dispatch_table_for_imports_map = roots.wasm_dispatch_table_for_imports_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_dispatch_table_for_imports_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_dispatch_table_for_imports_map)");
        let wasm_exported_function_data_map = roots.wasm_exported_function_data_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_exported_function_data_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_exported_function_data_map)");
        let wasm_import_data_map = roots.wasm_import_data_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_import_data_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_import_data_map)");
        let wasm_internal_function_map = roots.wasm_internal_function_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_internal_function_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_internal_function_map)");
        let wasm_suspender_object_map = roots.wasm_suspender_object_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_suspender_object_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_suspender_object_map)");
        let wasm_trusted_instance_data_map = roots.wasm_trusted_instance_data_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_trusted_instance_data_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_trusted_instance_data_map)");
        let bytecode_array_map = roots.bytecode_array_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(bytecode_array_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(bytecode_array_map)");
        let trusted_byte_array_map = roots.trusted_byte_array_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(trusted_byte_array_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(trusted_byte_array_map)");
        let trusted_fixed_array_map = roots.trusted_fixed_array_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(trusted_fixed_array_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(trusted_fixed_array_map)");
        let uncompiled_data_without_preparse_data_map = roots.uncompiled_data_without_preparse_data_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(uncompiled_data_without_preparse_data_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(uncompiled_data_without_preparse_data_map)");
        let uncompiled_data_with_preparse_data_map = roots.uncompiled_data_with_preparse_data_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(uncompiled_data_with_preparse_data_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(uncompiled_data_with_preparse_data_map)");
        let uncompiled_data_without_preparse_data_with_job_map =
            roots.uncompiled_data_without_preparse_data_with_job_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                uncompiled_data_without_preparse_data_with_job_map.base,
            )),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"RO_SPACE == GetSpaceFromObject(uncompiled_data_without_preparse_data_with_job_map)"
        );
        let uncompiled_data_with_preparse_data_and_job_map =
            roots.uncompiled_data_with_preparse_data_and_job_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                uncompiled_data_with_preparse_data_and_job_map.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(uncompiled_data_with_preparse_data_and_job_map)");
        let seq_two_byte_string_map = roots.seq_two_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(seq_two_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(seq_two_byte_string_map)");
        let cons_two_byte_string_map = roots.cons_two_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(cons_two_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(cons_two_byte_string_map)");
        let cons_one_byte_string_map = roots.cons_one_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(cons_one_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(cons_one_byte_string_map)");
        let thin_two_byte_string_map = roots.thin_two_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(thin_two_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(thin_two_byte_string_map)");
        let thin_one_byte_string_map = roots.thin_one_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(thin_one_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(thin_one_byte_string_map)");
        let sliced_two_byte_string_map = roots.sliced_two_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(sliced_two_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(sliced_two_byte_string_map)");
        let sliced_one_byte_string_map = roots.sliced_one_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(sliced_one_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(sliced_one_byte_string_map)");
        let external_two_byte_string_map = roots.external_two_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(external_two_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(external_two_byte_string_map)");
        let external_one_byte_string_map = roots.external_one_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(external_one_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(external_one_byte_string_map)");
        let internalized_two_byte_string_map = roots.internalized_two_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(internalized_two_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(internalized_two_byte_string_map)");
        let external_internalized_two_byte_string_map = roots.external_internalized_two_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(external_internalized_two_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(external_internalized_two_byte_string_map)");
        let external_internalized_one_byte_string_map = roots.external_internalized_one_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(external_internalized_one_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(external_internalized_one_byte_string_map)");
        let uncached_external_internalized_two_byte_string_map =
            roots.uncached_external_internalized_two_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                uncached_external_internalized_two_byte_string_map.base,
            )),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"RO_SPACE == GetSpaceFromObject(uncached_external_internalized_two_byte_string_map)"
        );
        let uncached_external_internalized_one_byte_string_map =
            roots.uncached_external_internalized_one_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                uncached_external_internalized_one_byte_string_map.base,
            )),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"RO_SPACE == GetSpaceFromObject(uncached_external_internalized_one_byte_string_map)"
        );
        let uncached_external_two_byte_string_map = roots.uncached_external_two_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(uncached_external_two_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(uncached_external_two_byte_string_map)");
        let uncached_external_one_byte_string_map = roots.uncached_external_one_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(uncached_external_one_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(uncached_external_one_byte_string_map)");
        let shared_seq_one_byte_string_map = roots.shared_seq_one_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(shared_seq_one_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(shared_seq_one_byte_string_map)");
        let shared_seq_two_byte_string_map = roots.shared_seq_two_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(shared_seq_two_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(shared_seq_two_byte_string_map)");
        let shared_external_one_byte_string_map = roots.shared_external_one_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(shared_external_one_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(shared_external_one_byte_string_map)");
        let shared_external_two_byte_string_map = roots.shared_external_two_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(shared_external_two_byte_string_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(shared_external_two_byte_string_map)");
        let shared_uncached_external_one_byte_string_map =
            roots.shared_uncached_external_one_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                shared_uncached_external_one_byte_string_map.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(shared_uncached_external_one_byte_string_map)");
        let shared_uncached_external_two_byte_string_map =
            roots.shared_uncached_external_two_byte_string_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                shared_uncached_external_two_byte_string_map.base,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(shared_uncached_external_two_byte_string_map)");
        let undefined_map = roots.undefined_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(undefined_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(undefined_map)");
        let null_map = roots.null_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(null_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(null_map)");
        let boolean_map = roots.boolean_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(boolean_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(boolean_map)");
        let hole_map = roots.hole_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(hole_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(hole_map)");
        let descriptor_array_map = roots.descriptor_array_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(descriptor_array_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(descriptor_array_map)");
        let on_heap_basic_block_profiler_data_map = roots.on_heap_basic_block_profiler_data_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(on_heap_basic_block_profiler_data_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(on_heap_basic_block_profiler_data_map)");
        let turbofan_bitset_type_map = roots.turbofan_bitset_type_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(turbofan_bitset_type_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(turbofan_bitset_type_map)");
        let turbofan_union_type_map = roots.turbofan_union_type_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(turbofan_union_type_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(turbofan_union_type_map)");
        let turbofan_range_type_map = roots.turbofan_range_type_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(turbofan_range_type_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(turbofan_range_type_map)");
        let turbofan_heap_constant_type_map = roots.turbofan_heap_constant_type_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(turbofan_heap_constant_type_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(turbofan_heap_constant_type_map)");
        let turbofan_other_number_constant_type_map = roots.turbofan_other_number_constant_type_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(turbofan_other_number_constant_type_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(turbofan_other_number_constant_type_map)");
        let turboshaft_word32range_type_map = roots.turboshaft_word32range_type_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(turboshaft_word32range_type_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(turboshaft_word32range_type_map)");
        let turboshaft_word32set_type_map = roots.turboshaft_word32set_type_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(turboshaft_word32set_type_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(turboshaft_word32set_type_map)");
        let turboshaft_word64range_type_map = roots.turboshaft_word64range_type_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(turboshaft_word64range_type_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(turboshaft_word64range_type_map)");
        let turboshaft_word64set_type_map = roots.turboshaft_word64set_type_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(turboshaft_word64set_type_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(turboshaft_word64set_type_map)");
        let turboshaft_float64range_type_map = roots.turboshaft_float64range_type_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(turboshaft_float64range_type_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(turboshaft_float64range_type_map)");
        let turboshaft_float64set_type_map = roots.turboshaft_float64set_type_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(turboshaft_float64set_type_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(turboshaft_float64set_type_map)");
        let sort_state_map = roots.sort_state_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(sort_state_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(sort_state_map)");
        let wasm_fast_api_call_data_map = roots.wasm_fast_api_call_data_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_fast_api_call_data_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_fast_api_call_data_map)");
        let wasm_string_view_iter_map = roots.wasm_string_view_iter_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_string_view_iter_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_string_view_iter_map)");
        let empty_byte_array = roots.empty_byte_array().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_byte_array.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_byte_array)");
        let empty_object_boilerplate_description = roots.empty_object_boilerplate_description().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_object_boilerplate_description.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_object_boilerplate_description)");
        let empty_array_boilerplate_description = roots.empty_array_boilerplate_description().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_array_boilerplate_description.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_array_boilerplate_description)");
        let empty_closure_feedback_cell_array = roots.empty_closure_feedback_cell_array().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_closure_feedback_cell_array.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_closure_feedback_cell_array)");
        let empty_slow_element_dictionary = roots.empty_slow_element_dictionary().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_slow_element_dictionary.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_slow_element_dictionary)");
        let empty_ordered_hash_map = roots.empty_ordered_hash_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_ordered_hash_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_ordered_hash_map)");
        let empty_ordered_hash_set = roots.empty_ordered_hash_set().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_ordered_hash_set.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_ordered_hash_set)");
        let empty_feedback_metadata = roots.empty_feedback_metadata().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_feedback_metadata.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_feedback_metadata)");
        let empty_property_dictionary = roots.empty_property_dictionary().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_property_dictionary.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_property_dictionary)");
        let empty_ordered_property_dictionary = roots.empty_ordered_property_dictionary().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_ordered_property_dictionary.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_ordered_property_dictionary)");
        let empty_swiss_property_dictionary = roots.empty_swiss_property_dictionary().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_swiss_property_dictionary.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_swiss_property_dictionary)");
        let noop_named_interceptor_info = roots.noop_named_interceptor_info().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(noop_named_interceptor_info.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(noop_named_interceptor_info)");
        let noop_indexed_interceptor_info = roots.noop_indexed_interceptor_info().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(noop_indexed_interceptor_info.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(noop_indexed_interceptor_info)");
        let empty_array_list = roots.empty_array_list().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_array_list.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_array_list)");
        let empty_weak_fixed_array = roots.empty_weak_fixed_array().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_weak_fixed_array.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_weak_fixed_array)");
        let nan_value = roots.nan_value().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(nan_value.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(nan_value)");
        let undefined_nan_value = roots.undefined_nan_value().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(undefined_nan_value.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(undefined_nan_value)");
        let hole_nan_value = roots.hole_nan_value().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(hole_nan_value.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(hole_nan_value)");
        let infinity_value = roots.infinity_value().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(infinity_value.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(infinity_value)");
        let minus_zero_value = roots.minus_zero_value().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(minus_zero_value.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(minus_zero_value)");
        let minus_infinity_value = roots.minus_infinity_value().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(minus_infinity_value.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(minus_infinity_value)");
        let max_safe_integer = roots.max_safe_integer().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(max_safe_integer.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(max_safe_integer)");
        let max_uint_32 = roots.max_uint_32().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(max_uint_32.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(max_uint_32)");
        let smi_min_value = roots.smi_min_value().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(smi_min_value.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(smi_min_value)");
        let smi_max_value_plus_one = roots.smi_max_value_plus_one().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(smi_max_value_plus_one.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(smi_max_value_plus_one)");
        let self_reference_marker = roots.self_reference_marker().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(self_reference_marker.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(self_reference_marker)");
        let basic_block_counters_marker = roots.basic_block_counters_marker().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(basic_block_counters_marker.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(basic_block_counters_marker)");
        let global_this_binding_scope_info = roots.global_this_binding_scope_info().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(global_this_binding_scope_info.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(global_this_binding_scope_info)");
        let empty_function_scope_info = roots.empty_function_scope_info().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_function_scope_info.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_function_scope_info)");
        let native_scope_info = roots.native_scope_info().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(native_scope_info.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(native_scope_info)");
        let shadow_realm_scope_info = roots.shadow_realm_scope_info().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(shadow_realm_scope_info.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(shadow_realm_scope_info)");
        let empty_symbol_table = roots.empty_symbol_table().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(empty_symbol_table.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(empty_symbol_table)");
        let undefined_context_cell = roots.undefined_context_cell().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(undefined_context_cell.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(undefined_context_cell)");
        let hash_seed = roots.hash_seed().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(hash_seed.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(hash_seed)");
        let preallocated_number_string_table = roots.preallocated_number_string_table().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(preallocated_number_string_table.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(preallocated_number_string_table)");
        let wasm_null = roots.wasm_null().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_null.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_null)");
        let enumerable_string = roots.enumerable_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(enumerable_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(enumerable_string)");
        let configurable_string = roots.configurable_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(configurable_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(configurable_string)");
        let value_string = roots.value_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(value_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(value_string)");
        let writable_string = roots.writable_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(writable_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(writable_string)");
        let adoptText_string = roots.adoptText_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(adoptText_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(adoptText_string)");
        let approximatelySign_string = roots.approximatelySign_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(approximatelySign_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(approximatelySign_string)");
        let baseName_string = roots.baseName_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(baseName_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(baseName_string)");
        let accounting_string = roots.accounting_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(accounting_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(accounting_string)");
        let breakType_string = roots.breakType_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(breakType_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(breakType_string)");
        let calendars_string = roots.calendars_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(calendars_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(calendars_string)");
        let cardinal_string = roots.cardinal_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(cardinal_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(cardinal_string)");
        let caseFirst_string = roots.caseFirst_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(caseFirst_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(caseFirst_string)");
        let ceil_string = roots.ceil_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ceil_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ceil_string)");
        let compare_string = roots.compare_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(compare_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(compare_string)");
        let collation_string = roots.collation_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(collation_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(collation_string)");
        let collations_string = roots.collations_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(collations_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(collations_string)");
        let compact_string = roots.compact_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(compact_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(compact_string)");
        let compactDisplay_string = roots.compactDisplay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(compactDisplay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(compactDisplay_string)");
        let currency_string = roots.currency_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(currency_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(currency_string)");
        let currencyDisplay_string = roots.currencyDisplay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(currencyDisplay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(currencyDisplay_string)");
        let currencySign_string = roots.currencySign_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(currencySign_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(currencySign_string)");
        let dateStyle_string = roots.dateStyle_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dateStyle_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dateStyle_string)");
        let dateTimeField_string = roots.dateTimeField_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dateTimeField_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dateTimeField_string)");
        let dayPeriod_string = roots.dayPeriod_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dayPeriod_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dayPeriod_string)");
        let daysDisplay_string = roots.daysDisplay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(daysDisplay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(daysDisplay_string)");
        let decimal_string = roots.decimal_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(decimal_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(decimal_string)");
        let dialect_string = roots.dialect_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dialect_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dialect_string)");
        let digital_string = roots.digital_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(digital_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(digital_string)");
        let endRange_string = roots.endRange_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(endRange_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(endRange_string)");
        let engineering_string = roots.engineering_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(engineering_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(engineering_string)");
        let exceptZero_string = roots.exceptZero_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(exceptZero_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(exceptZero_string)");
        let expand_string = roots.expand_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(expand_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(expand_string)");
        let exponentInteger_string = roots.exponentInteger_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(exponentInteger_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(exponentInteger_string)");
        let exponentMinusSign_string = roots.exponentMinusSign_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(exponentMinusSign_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(exponentMinusSign_string)");
        let exponentSeparator_string = roots.exponentSeparator_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(exponentSeparator_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(exponentSeparator_string)");
        let fallback_string = roots.fallback_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(fallback_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(fallback_string)");
        let first_string = roots.first_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(first_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(first_string)");
        let firstDay_string = roots.firstDay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(firstDay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(firstDay_string)");
        let firstDayOfWeek_string = roots.firstDayOfWeek_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(firstDayOfWeek_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(firstDayOfWeek_string)");
        let floor_string = roots.floor_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(floor_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(floor_string)");
        let format_string = roots.format_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(format_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(format_string)");
        let formatMatcher_string = roots.formatMatcher_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(formatMatcher_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(formatMatcher_string)");
        let fraction_string = roots.fraction_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(fraction_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(fraction_string)");
        let fractionalDigits_string = roots.fractionalDigits_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(fractionalDigits_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(fractionalDigits_string)");
        let fractionalSecond_string = roots.fractionalSecond_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(fractionalSecond_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(fractionalSecond_string)");
        let full_string = roots.full_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(full_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(full_string)");
        let granularity_string = roots.granularity_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(granularity_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(granularity_string)");
        let grapheme_string = roots.grapheme_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(grapheme_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(grapheme_string)");
        let group_string = roots.group_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(group_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(group_string)");
        let h11_string = roots.h11_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(h11_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(h11_string)");
        let h12_string = roots.h12_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(h12_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(h12_string)");
        let h23_string = roots.h23_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(h23_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(h23_string)");
        let h24_string = roots.h24_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(h24_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(h24_string)");
        let halfCeil_string = roots.halfCeil_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(halfCeil_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(halfCeil_string)");
        let halfEven_string = roots.halfEven_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(halfEven_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(halfEven_string)");
        let halfExpand_string = roots.halfExpand_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(halfExpand_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(halfExpand_string)");
        let halfFloor_string = roots.halfFloor_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(halfFloor_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(halfFloor_string)");
        let halfTrunc_string = roots.halfTrunc_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(halfTrunc_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(halfTrunc_string)");
        let hour12_string = roots.hour12_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(hour12_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(hour12_string)");
        let hourCycle_string = roots.hourCycle_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(hourCycle_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(hourCycle_string)");
        let hourCycles_string = roots.hourCycles_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(hourCycles_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(hourCycles_string)");
        let hoursDisplay_string = roots.hoursDisplay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(hoursDisplay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(hoursDisplay_string)");
        let ideo_string = roots.ideo_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ideo_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ideo_string)");
        let ignorePunctuation_string = roots.ignorePunctuation_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ignorePunctuation_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ignorePunctuation_string)");
        let Invalid_Date_string = roots.Invalid_Date_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Invalid_Date_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Invalid_Date_string)");
        let integer_string = roots.integer_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(integer_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(integer_string)");
        let isWordLike_string = roots.isWordLike_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(isWordLike_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(isWordLike_string)");
        let kana_string = roots.kana_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(kana_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(kana_string)");
        let language_string = roots.language_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(language_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(language_string)");
        let languageDisplay_string = roots.languageDisplay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(languageDisplay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(languageDisplay_string)");
        let lessPrecision_string = roots.lessPrecision_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(lessPrecision_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(lessPrecision_string)");
        let letter_string = roots.letter_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(letter_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(letter_string)");
        let list_string = roots.list_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(list_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(list_string)");
        let literal_string = roots.literal_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(literal_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(literal_string)");
        let locale_string = roots.locale_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(locale_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(locale_string)");
        let localeMatcher_string = roots.localeMatcher_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(localeMatcher_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(localeMatcher_string)");
        let loose_string = roots.loose_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(loose_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(loose_string)");
        let lower_string = roots.lower_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(lower_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(lower_string)");
        let ltr_string = roots.ltr_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ltr_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ltr_string)");
        let maximumFractionDigits_string = roots.maximumFractionDigits_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(maximumFractionDigits_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(maximumFractionDigits_string)");
        let maximumSignificantDigits_string = roots.maximumSignificantDigits_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(maximumSignificantDigits_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(maximumSignificantDigits_string)");
        let microsecondsDisplay_string = roots.microsecondsDisplay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(microsecondsDisplay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(microsecondsDisplay_string)");
        let millisecondsDisplay_string = roots.millisecondsDisplay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(millisecondsDisplay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(millisecondsDisplay_string)");
        let min2_string = roots.min2_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(min2_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(min2_string)");
        let minimalDays_string = roots.minimalDays_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(minimalDays_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(minimalDays_string)");
        let minimumFractionDigits_string = roots.minimumFractionDigits_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(minimumFractionDigits_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(minimumFractionDigits_string)");
        let minimumIntegerDigits_string = roots.minimumIntegerDigits_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(minimumIntegerDigits_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(minimumIntegerDigits_string)");
        let minimumSignificantDigits_string = roots.minimumSignificantDigits_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(minimumSignificantDigits_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(minimumSignificantDigits_string)");
        let minus_0 = roots.minus_0().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(minus_0.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(minus_0)");
        let minusSign_string = roots.minusSign_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(minusSign_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(minusSign_string)");
        let minutesDisplay_string = roots.minutesDisplay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(minutesDisplay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(minutesDisplay_string)");
        let monthsDisplay_string = roots.monthsDisplay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(monthsDisplay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(monthsDisplay_string)");
        let morePrecision_string = roots.morePrecision_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(morePrecision_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(morePrecision_string)");
        let nan_string = roots.nan_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(nan_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(nan_string)");
        let nanosecondsDisplay_string = roots.nanosecondsDisplay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(nanosecondsDisplay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(nanosecondsDisplay_string)");
        let narrowSymbol_string = roots.narrowSymbol_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(narrowSymbol_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(narrowSymbol_string)");
        let negative_string = roots.negative_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(negative_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(negative_string)");
        let never_string = roots.never_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(never_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(never_string)");
        let none_string = roots.none_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(none_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(none_string)");
        let notation_string = roots.notation_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(notation_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(notation_string)");
        let normal_string = roots.normal_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(normal_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(normal_string)");
        let numberingSystem_string = roots.numberingSystem_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(numberingSystem_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(numberingSystem_string)");
        let numberingSystems_string = roots.numberingSystems_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(numberingSystems_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(numberingSystems_string)");
        let numeric_string = roots.numeric_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(numeric_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(numeric_string)");
        let ordinal_string = roots.ordinal_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ordinal_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ordinal_string)");
        let percentSign_string = roots.percentSign_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(percentSign_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(percentSign_string)");
        let plusSign_string = roots.plusSign_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(plusSign_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(plusSign_string)");
        let quarter_string = roots.quarter_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(quarter_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(quarter_string)");
        let region_string = roots.region_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(region_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(region_string)");
        let relatedYear_string = roots.relatedYear_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(relatedYear_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(relatedYear_string)");
        let roundingPriority_string = roots.roundingPriority_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(roundingPriority_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(roundingPriority_string)");
        let rtl_string = roots.rtl_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(rtl_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(rtl_string)");
        let scientific_string = roots.scientific_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(scientific_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(scientific_string)");
        let secondsDisplay_string = roots.secondsDisplay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(secondsDisplay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(secondsDisplay_string)");
        let segment_string = roots.segment_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(segment_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(segment_string)");
        let SegmentIterator_string = roots.SegmentIterator_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(SegmentIterator_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(SegmentIterator_string)");
        let Segments_string = roots.Segments_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Segments_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Segments_string)");
        let sensitivity_string = roots.sensitivity_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(sensitivity_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(sensitivity_string)");
        let sep_string = roots.sep_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(sep_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(sep_string)");
        let shared_string = roots.shared_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(shared_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(shared_string)");
        let signDisplay_string = roots.signDisplay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(signDisplay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(signDisplay_string)");
        let standard_string = roots.standard_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(standard_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(standard_string)");
        let startRange_string = roots.startRange_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(startRange_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(startRange_string)");
        let strict_string = roots.strict_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(strict_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(strict_string)");
        let stripIfInteger_string = roots.stripIfInteger_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(stripIfInteger_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(stripIfInteger_string)");
        let style_string = roots.style_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(style_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(style_string)");
        let term_string = roots.term_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(term_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(term_string)");
        let textInfo_string = roots.textInfo_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(textInfo_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(textInfo_string)");
        let timeStyle_string = roots.timeStyle_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(timeStyle_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(timeStyle_string)");
        let timeZones_string = roots.timeZones_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(timeZones_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(timeZones_string)");
        let trailingZeroDisplay_string = roots.trailingZeroDisplay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(trailingZeroDisplay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(trailingZeroDisplay_string)");
        let trunc_string = roots.trunc_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(trunc_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(trunc_string)");
        let two_digit_string = roots.two_digit_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(two_digit_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(two_digit_string)");
        let type_string = roots.type_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(type_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(type_string)");
        let unknown_string = roots.unknown_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(unknown_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(unknown_string)");
        let upper_string = roots.upper_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(upper_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(upper_string)");
        let usage_string = roots.usage_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(usage_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(usage_string)");
        let useGrouping_string = roots.useGrouping_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(useGrouping_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(useGrouping_string)");
        let unitDisplay_string = roots.unitDisplay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(unitDisplay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(unitDisplay_string)");
        let variants_string = roots.variants_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(variants_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(variants_string)");
        let weekday_string = roots.weekday_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(weekday_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(weekday_string)");
        let weekend_string = roots.weekend_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(weekend_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(weekend_string)");
        let weeksDisplay_string = roots.weeksDisplay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(weeksDisplay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(weeksDisplay_string)");
        let weekInfo_string = roots.weekInfo_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(weekInfo_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(weekInfo_string)");
        let yearName_string = roots.yearName_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(yearName_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(yearName_string)");
        let yearsDisplay_string = roots.yearsDisplay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(yearsDisplay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(yearsDisplay_string)");
        let ascii_nul_string = roots.ascii_nul_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_nul_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_nul_string)");
        let ascii_soh_string = roots.ascii_soh_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_soh_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_soh_string)");
        let ascii_stx_string = roots.ascii_stx_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_stx_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_stx_string)");
        let ascii_etx_string = roots.ascii_etx_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_etx_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_etx_string)");
        let ascii_eot_string = roots.ascii_eot_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_eot_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_eot_string)");
        let ascii_enq_string = roots.ascii_enq_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_enq_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_enq_string)");
        let ascii_ack_string = roots.ascii_ack_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_ack_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_ack_string)");
        let ascii_bel_string = roots.ascii_bel_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_bel_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_bel_string)");
        let ascii_bs_string = roots.ascii_bs_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_bs_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_bs_string)");
        let ascii_ht_string = roots.ascii_ht_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_ht_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_ht_string)");
        let ascii_lf_string = roots.ascii_lf_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_lf_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_lf_string)");
        let ascii_vt_string = roots.ascii_vt_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_vt_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_vt_string)");
        let ascii_ff_string = roots.ascii_ff_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_ff_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_ff_string)");
        let ascii_cr_string = roots.ascii_cr_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_cr_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_cr_string)");
        let ascii_so_string = roots.ascii_so_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_so_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_so_string)");
        let ascii_si_string = roots.ascii_si_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_si_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_si_string)");
        let ascii_dle_string = roots.ascii_dle_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_dle_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_dle_string)");
        let ascii_dc1_string = roots.ascii_dc1_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_dc1_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_dc1_string)");
        let ascii_dc2_string = roots.ascii_dc2_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_dc2_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_dc2_string)");
        let ascii_dc3_string = roots.ascii_dc3_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_dc3_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_dc3_string)");
        let ascii_dc4_string = roots.ascii_dc4_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_dc4_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_dc4_string)");
        let ascii_nak_string = roots.ascii_nak_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_nak_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_nak_string)");
        let ascii_syn_string = roots.ascii_syn_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_syn_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_syn_string)");
        let ascii_etb_string = roots.ascii_etb_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_etb_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_etb_string)");
        let ascii_can_string = roots.ascii_can_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_can_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_can_string)");
        let ascii_em_string = roots.ascii_em_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_em_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_em_string)");
        let ascii_sub_string = roots.ascii_sub_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_sub_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_sub_string)");
        let ascii_esc_string = roots.ascii_esc_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_esc_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_esc_string)");
        let ascii_fs_string = roots.ascii_fs_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_fs_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_fs_string)");
        let ascii_gs_string = roots.ascii_gs_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_gs_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_gs_string)");
        let ascii_rs_string = roots.ascii_rs_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_rs_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_rs_string)");
        let ascii_us_string = roots.ascii_us_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_us_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_us_string)");
        let space_string = roots.space_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(space_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(space_string)");
        let exclamation_mark_string = roots.exclamation_mark_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(exclamation_mark_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(exclamation_mark_string)");
        let double_quotes_string = roots.double_quotes_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(double_quotes_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(double_quotes_string)");
        let hash_string = roots.hash_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(hash_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(hash_string)");
        let dollar_string = roots.dollar_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dollar_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dollar_string)");
        let percent_sign_string = roots.percent_sign_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(percent_sign_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(percent_sign_string)");
        let ampersand_string = roots.ampersand_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ampersand_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ampersand_string)");
        let single_quote_string = roots.single_quote_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(single_quote_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(single_quote_string)");
        let open_parenthesis_string = roots.open_parenthesis_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(open_parenthesis_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(open_parenthesis_string)");
        let close_parenthesis_string = roots.close_parenthesis_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(close_parenthesis_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(close_parenthesis_string)");
        let asterisk_string = roots.asterisk_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(asterisk_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(asterisk_string)");
        let plus_string = roots.plus_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(plus_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(plus_string)");
        let comma_string = roots.comma_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(comma_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(comma_string)");
        let minus_string = roots.minus_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(minus_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(minus_string)");
        let dot_string = roots.dot_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dot_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dot_string)");
        let slash_string = roots.slash_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(slash_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(slash_string)");
        let zero_string = roots.zero_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(zero_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(zero_string)");
        let one_string = roots.one_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(one_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(one_string)");
        let two_string = roots.two_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(two_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(two_string)");
        let three_string = roots.three_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(three_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(three_string)");
        let four_string = roots.four_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(four_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(four_string)");
        let five_string = roots.five_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(five_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(five_string)");
        let six_string = roots.six_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(six_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(six_string)");
        let seven_string = roots.seven_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(seven_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(seven_string)");
        let eight_string = roots.eight_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(eight_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(eight_string)");
        let nine_string = roots.nine_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(nine_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(nine_string)");
        let colon_string = roots.colon_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(colon_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(colon_string)");
        let semicolon_string = roots.semicolon_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(semicolon_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(semicolon_string)");
        let less_than_string = roots.less_than_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(less_than_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(less_than_string)");
        let equals_string = roots.equals_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(equals_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(equals_string)");
        let greater_than_string = roots.greater_than_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(greater_than_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(greater_than_string)");
        let question_mark_string = roots.question_mark_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(question_mark_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(question_mark_string)");
        let at_sign_string = roots.at_sign_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(at_sign_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(at_sign_string)");
        let A_string = roots.A_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(A_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(A_string)");
        let B_string = roots.B_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(B_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(B_string)");
        let C_string = roots.C_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(C_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(C_string)");
        let D_string = roots.D_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(D_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(D_string)");
        let E_string = roots.E_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(E_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(E_string)");
        let F_string = roots.F_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(F_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(F_string)");
        let G_string = roots.G_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(G_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(G_string)");
        let H_string = roots.H_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(H_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(H_string)");
        let I_string = roots.I_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(I_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(I_string)");
        let J_string = roots.J_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(J_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(J_string)");
        let K_string = roots.K_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(K_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(K_string)");
        let L_string = roots.L_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(L_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(L_string)");
        let M_string = roots.M_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(M_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(M_string)");
        let N_string = roots.N_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(N_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(N_string)");
        let O_string = roots.O_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(O_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(O_string)");
        let P_string = roots.P_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(P_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(P_string)");
        let Q_string = roots.Q_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Q_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Q_string)");
        let R_string = roots.R_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(R_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(R_string)");
        let S_string = roots.S_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(S_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(S_string)");
        let T_string = roots.T_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(T_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(T_string)");
        let U_string = roots.U_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(U_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(U_string)");
        let V_string = roots.V_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(V_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(V_string)");
        let W_string = roots.W_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(W_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(W_string)");
        let X_string = roots.X_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(X_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(X_string)");
        let Y_string = roots.Y_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Y_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Y_string)");
        let Z_string = roots.Z_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Z_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Z_string)");
        let open_bracket_string = roots.open_bracket_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(open_bracket_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(open_bracket_string)");
        let backslash_string = roots.backslash_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(backslash_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(backslash_string)");
        let close_bracket_string = roots.close_bracket_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(close_bracket_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(close_bracket_string)");
        let caret_string = roots.caret_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(caret_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(caret_string)");
        let underscore_string = roots.underscore_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(underscore_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(underscore_string)");
        let backtick_string = roots.backtick_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(backtick_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(backtick_string)");
        let a_string = roots.a_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(a_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(a_string)");
        let b_string = roots.b_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(b_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(b_string)");
        let c_string = roots.c_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(c_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(c_string)");
        let d_string = roots.d_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(d_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(d_string)");
        let e_string = roots.e_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(e_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(e_string)");
        let f_string = roots.f_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(f_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(f_string)");
        let g_string = roots.g_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(g_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(g_string)");
        let h_string = roots.h_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(h_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(h_string)");
        let i_string = roots.i_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(i_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(i_string)");
        let j_string = roots.j_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(j_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(j_string)");
        let k_string = roots.k_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(k_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(k_string)");
        let l_string = roots.l_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(l_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(l_string)");
        let m_string = roots.m_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(m_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(m_string)");
        let n_string = roots.n_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(n_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(n_string)");
        let o_string = roots.o_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(o_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(o_string)");
        let p_string = roots.p_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(p_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(p_string)");
        let q_string = roots.q_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(q_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(q_string)");
        let r_string = roots.r_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(r_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(r_string)");
        let s_string = roots.s_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(s_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(s_string)");
        let t_string = roots.t_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(t_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(t_string)");
        let u_string = roots.u_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(u_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(u_string)");
        let v_string = roots.v_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(v_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(v_string)");
        let w_string = roots.w_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(w_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(w_string)");
        let x_string = roots.x_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(x_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(x_string)");
        let y_string = roots.y_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(y_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(y_string)");
        let z_string = roots.z_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(z_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(z_string)");
        let open_brace_string = roots.open_brace_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(open_brace_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(open_brace_string)");
        let pipe_string = roots.pipe_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(pipe_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(pipe_string)");
        let close_brace_string = roots.close_brace_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(close_brace_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(close_brace_string)");
        let tilde_string = roots.tilde_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(tilde_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(tilde_string)");
        let ascii_del_string = roots.ascii_del_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ascii_del_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ascii_del_string)");
        let latin1_80_string = roots.latin1_80_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_80_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_80_string)");
        let latin1_81_string = roots.latin1_81_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_81_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_81_string)");
        let latin1_82_string = roots.latin1_82_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_82_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_82_string)");
        let latin1_83_string = roots.latin1_83_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_83_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_83_string)");
        let latin1_84_string = roots.latin1_84_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_84_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_84_string)");
        let latin1_85_string = roots.latin1_85_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_85_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_85_string)");
        let latin1_86_string = roots.latin1_86_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_86_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_86_string)");
        let latin1_87_string = roots.latin1_87_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_87_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_87_string)");
        let latin1_88_string = roots.latin1_88_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_88_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_88_string)");
        let latin1_89_string = roots.latin1_89_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_89_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_89_string)");
        let latin1_8a_string = roots.latin1_8a_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_8a_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_8a_string)");
        let latin1_8b_string = roots.latin1_8b_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_8b_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_8b_string)");
        let latin1_8c_string = roots.latin1_8c_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_8c_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_8c_string)");
        let latin1_8d_string = roots.latin1_8d_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_8d_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_8d_string)");
        let latin1_8e_string = roots.latin1_8e_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_8e_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_8e_string)");
        let latin1_8f_string = roots.latin1_8f_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_8f_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_8f_string)");
        let latin1_90_string = roots.latin1_90_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_90_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_90_string)");
        let latin1_91_string = roots.latin1_91_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_91_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_91_string)");
        let latin1_92_string = roots.latin1_92_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_92_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_92_string)");
        let latin1_93_string = roots.latin1_93_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_93_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_93_string)");
        let latin1_94_string = roots.latin1_94_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_94_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_94_string)");
        let latin1_95_string = roots.latin1_95_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_95_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_95_string)");
        let latin1_96_string = roots.latin1_96_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_96_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_96_string)");
        let latin1_97_string = roots.latin1_97_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_97_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_97_string)");
        let latin1_98_string = roots.latin1_98_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_98_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_98_string)");
        let latin1_99_string = roots.latin1_99_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_99_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_99_string)");
        let latin1_9a_string = roots.latin1_9a_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_9a_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_9a_string)");
        let latin1_9b_string = roots.latin1_9b_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_9b_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_9b_string)");
        let latin1_9c_string = roots.latin1_9c_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_9c_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_9c_string)");
        let latin1_9d_string = roots.latin1_9d_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_9d_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_9d_string)");
        let latin1_9e_string = roots.latin1_9e_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_9e_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_9e_string)");
        let latin1_9f_string = roots.latin1_9f_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_9f_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_9f_string)");
        let latin1_a0_string = roots.latin1_a0_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_a0_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a0_string)");
        let latin1_a1_string = roots.latin1_a1_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_a1_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a1_string)");
        let latin1_a2_string = roots.latin1_a2_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_a2_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a2_string)");
        let latin1_a3_string = roots.latin1_a3_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_a3_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a3_string)");
        let latin1_a4_string = roots.latin1_a4_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_a4_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a4_string)");
        let latin1_a5_string = roots.latin1_a5_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_a5_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a5_string)");
        let latin1_a6_string = roots.latin1_a6_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_a6_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a6_string)");
        let latin1_a7_string = roots.latin1_a7_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_a7_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a7_string)");
        let latin1_a8_string = roots.latin1_a8_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_a8_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a8_string)");
        let latin1_a9_string = roots.latin1_a9_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_a9_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_a9_string)");
        let latin1_aa_string = roots.latin1_aa_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_aa_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_aa_string)");
        let latin1_ab_string = roots.latin1_ab_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_ab_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ab_string)");
        let latin1_ac_string = roots.latin1_ac_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_ac_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ac_string)");
        let latin1_ad_string = roots.latin1_ad_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_ad_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ad_string)");
        let latin1_ae_string = roots.latin1_ae_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_ae_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ae_string)");
        let latin1_af_string = roots.latin1_af_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_af_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_af_string)");
        let latin1_b0_string = roots.latin1_b0_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_b0_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b0_string)");
        let latin1_b1_string = roots.latin1_b1_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_b1_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b1_string)");
        let latin1_b2_string = roots.latin1_b2_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_b2_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b2_string)");
        let latin1_b3_string = roots.latin1_b3_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_b3_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b3_string)");
        let latin1_b4_string = roots.latin1_b4_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_b4_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b4_string)");
        let latin1_b5_string = roots.latin1_b5_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_b5_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b5_string)");
        let latin1_b6_string = roots.latin1_b6_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_b6_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b6_string)");
        let latin1_b7_string = roots.latin1_b7_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_b7_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b7_string)");
        let latin1_b8_string = roots.latin1_b8_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_b8_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b8_string)");
        let latin1_b9_string = roots.latin1_b9_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_b9_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_b9_string)");
        let latin1_ba_string = roots.latin1_ba_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_ba_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ba_string)");
        let latin1_bb_string = roots.latin1_bb_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_bb_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_bb_string)");
        let latin1_bc_string = roots.latin1_bc_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_bc_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_bc_string)");
        let latin1_bd_string = roots.latin1_bd_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_bd_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_bd_string)");
        let latin1_be_string = roots.latin1_be_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_be_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_be_string)");
        let latin1_bf_string = roots.latin1_bf_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_bf_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_bf_string)");
        let latin1_c0_string = roots.latin1_c0_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_c0_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c0_string)");
        let latin1_c1_string = roots.latin1_c1_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_c1_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c1_string)");
        let latin1_c2_string = roots.latin1_c2_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_c2_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c2_string)");
        let latin1_c3_string = roots.latin1_c3_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_c3_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c3_string)");
        let latin1_c4_string = roots.latin1_c4_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_c4_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c4_string)");
        let latin1_c5_string = roots.latin1_c5_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_c5_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c5_string)");
        let latin1_c6_string = roots.latin1_c6_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_c6_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c6_string)");
        let latin1_c7_string = roots.latin1_c7_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_c7_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c7_string)");
        let latin1_c8_string = roots.latin1_c8_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_c8_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c8_string)");
        let latin1_c9_string = roots.latin1_c9_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_c9_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_c9_string)");
        let latin1_ca_string = roots.latin1_ca_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_ca_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ca_string)");
        let latin1_cb_string = roots.latin1_cb_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_cb_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_cb_string)");
        let latin1_cc_string = roots.latin1_cc_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_cc_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_cc_string)");
        let latin1_cd_string = roots.latin1_cd_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_cd_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_cd_string)");
        let latin1_ce_string = roots.latin1_ce_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_ce_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ce_string)");
        let latin1_cf_string = roots.latin1_cf_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_cf_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_cf_string)");
        let latin1_d0_string = roots.latin1_d0_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_d0_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d0_string)");
        let latin1_d1_string = roots.latin1_d1_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_d1_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d1_string)");
        let latin1_d2_string = roots.latin1_d2_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_d2_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d2_string)");
        let latin1_d3_string = roots.latin1_d3_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_d3_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d3_string)");
        let latin1_d4_string = roots.latin1_d4_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_d4_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d4_string)");
        let latin1_d5_string = roots.latin1_d5_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_d5_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d5_string)");
        let latin1_d6_string = roots.latin1_d6_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_d6_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d6_string)");
        let latin1_d7_string = roots.latin1_d7_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_d7_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d7_string)");
        let latin1_d8_string = roots.latin1_d8_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_d8_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d8_string)");
        let latin1_d9_string = roots.latin1_d9_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_d9_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_d9_string)");
        let latin1_da_string = roots.latin1_da_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_da_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_da_string)");
        let latin1_db_string = roots.latin1_db_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_db_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_db_string)");
        let latin1_dc_string = roots.latin1_dc_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_dc_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_dc_string)");
        let latin1_dd_string = roots.latin1_dd_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_dd_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_dd_string)");
        let latin1_de_string = roots.latin1_de_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_de_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_de_string)");
        let latin1_df_string = roots.latin1_df_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_df_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_df_string)");
        let latin1_e0_string = roots.latin1_e0_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_e0_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e0_string)");
        let latin1_e1_string = roots.latin1_e1_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_e1_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e1_string)");
        let latin1_e2_string = roots.latin1_e2_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_e2_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e2_string)");
        let latin1_e3_string = roots.latin1_e3_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_e3_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e3_string)");
        let latin1_e4_string = roots.latin1_e4_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_e4_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e4_string)");
        let latin1_e5_string = roots.latin1_e5_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_e5_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e5_string)");
        let latin1_e6_string = roots.latin1_e6_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_e6_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e6_string)");
        let latin1_e7_string = roots.latin1_e7_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_e7_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e7_string)");
        let latin1_e8_string = roots.latin1_e8_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_e8_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e8_string)");
        let latin1_e9_string = roots.latin1_e9_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_e9_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_e9_string)");
        let latin1_ea_string = roots.latin1_ea_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_ea_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ea_string)");
        let latin1_eb_string = roots.latin1_eb_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_eb_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_eb_string)");
        let latin1_ec_string = roots.latin1_ec_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_ec_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ec_string)");
        let latin1_ed_string = roots.latin1_ed_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_ed_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ed_string)");
        let latin1_ee_string = roots.latin1_ee_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_ee_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ee_string)");
        let latin1_ef_string = roots.latin1_ef_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_ef_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ef_string)");
        let latin1_f0_string = roots.latin1_f0_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_f0_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f0_string)");
        let latin1_f1_string = roots.latin1_f1_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_f1_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f1_string)");
        let latin1_f2_string = roots.latin1_f2_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_f2_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f2_string)");
        let latin1_f3_string = roots.latin1_f3_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_f3_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f3_string)");
        let latin1_f4_string = roots.latin1_f4_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_f4_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f4_string)");
        let latin1_f5_string = roots.latin1_f5_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_f5_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f5_string)");
        let latin1_f6_string = roots.latin1_f6_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_f6_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f6_string)");
        let latin1_f7_string = roots.latin1_f7_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_f7_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f7_string)");
        let latin1_f8_string = roots.latin1_f8_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_f8_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f8_string)");
        let latin1_f9_string = roots.latin1_f9_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_f9_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_f9_string)");
        let latin1_fa_string = roots.latin1_fa_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_fa_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_fa_string)");
        let latin1_fb_string = roots.latin1_fb_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_fb_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_fb_string)");
        let latin1_fc_string = roots.latin1_fc_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_fc_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_fc_string)");
        let latin1_fd_string = roots.latin1_fd_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_fd_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_fd_string)");
        let latin1_fe_string = roots.latin1_fe_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_fe_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_fe_string)");
        let latin1_ff_string = roots.latin1_ff_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(latin1_ff_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(latin1_ff_string)");
        let add_string = roots.add_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(add_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(add_string)");
        let AggregateError_string = roots.AggregateError_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(AggregateError_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(AggregateError_string)");
        let alphabet_string = roots.alphabet_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(alphabet_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(alphabet_string)");
        let always_string = roots.always_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(always_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(always_string)");
        let anonymous_string = roots.anonymous_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(anonymous_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(anonymous_string)");
        let apply_string = roots.apply_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(apply_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(apply_string)");
        let Arguments_string = roots.Arguments_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Arguments_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Arguments_string)");
        let arguments_string = roots.arguments_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(arguments_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(arguments_string)");
        let arguments_to_string = roots.arguments_to_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(arguments_to_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(arguments_to_string)");
        let Array_string = roots.Array_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Array_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Array_string)");
        let array_to_string = roots.array_to_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(array_to_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(array_to_string)");
        let ArrayBuffer_string = roots.ArrayBuffer_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ArrayBuffer_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ArrayBuffer_string)");
        let ArrayIterator_string = roots.ArrayIterator_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ArrayIterator_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ArrayIterator_string)");
        let as_string = roots.as_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(as_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(as_string)");
        let assert_string = roots.assert_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(assert_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(assert_string)");
        let async_string = roots.async_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(async_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(async_string)");
        let auto_string = roots.auto_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(auto_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(auto_string)");
        let BigInt64Array_string = roots.BigInt64Array_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(BigInt64Array_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(BigInt64Array_string)");
        let BigInt_string = roots.BigInt_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(BigInt_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(BigInt_string)");
        let bigint_string = roots.bigint_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(bigint_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(bigint_string)");
        let BigUint64Array_string = roots.BigUint64Array_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(BigUint64Array_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(BigUint64Array_string)");
        let bind_string = roots.bind_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(bind_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(bind_string)");
        let blank_string = roots.blank_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(blank_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(blank_string)");
        let Boolean_string = roots.Boolean_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Boolean_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Boolean_string)");
        let boolean_string = roots.boolean_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(boolean_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(boolean_string)");
        let boolean_to_string = roots.boolean_to_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(boolean_to_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(boolean_to_string)");
        let bound__string = roots.bound__string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(bound__string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(bound__string)");
        let buffer_string = roots.buffer_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(buffer_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(buffer_string)");
        let byte_length_string = roots.byte_length_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(byte_length_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(byte_length_string)");
        let byte_offset_string = roots.byte_offset_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(byte_offset_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(byte_offset_string)");
        let calendar_string = roots.calendar_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(calendar_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(calendar_string)");
        let calendarId_string = roots.calendarId_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(calendarId_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(calendarId_string)");
        let calendarName_string = roots.calendarName_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(calendarName_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(calendarName_string)");
        let callee_string = roots.callee_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(callee_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(callee_string)");
        let caller_string = roots.caller_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(caller_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(caller_string)");
        let cause_string = roots.cause_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(cause_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(cause_string)");
        let character_string = roots.character_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(character_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(character_string)");
        let code_string = roots.code_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(code_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(code_string)");
        let column_string = roots.column_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(column_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(column_string)");
        let CompileError_string = roots.CompileError_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(CompileError_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(CompileError_string)");
        let computed_string = roots.computed_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(computed_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(computed_string)");
        let conjunction_string = roots.conjunction_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(conjunction_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(conjunction_string)");
        let console_string = roots.console_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(console_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(console_string)");
        let constrain_string = roots.constrain_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(constrain_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(constrain_string)");
        let construct_string = roots.construct_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(construct_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(construct_string)");
        let current_string = roots.current_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(current_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(current_string)");
        let Date_string = roots.Date_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Date_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Date_string)");
        let date_to_string = roots.date_to_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(date_to_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(date_to_string)");
        let dateAdd_string = roots.dateAdd_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dateAdd_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dateAdd_string)");
        let dateFromFields_string = roots.dateFromFields_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dateFromFields_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dateFromFields_string)");
        let dateUntil_string = roots.dateUntil_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dateUntil_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dateUntil_string)");
        let day_string = roots.day_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(day_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(day_string)");
        let dayOfWeek_string = roots.dayOfWeek_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dayOfWeek_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dayOfWeek_string)");
        let dayOfYear_string = roots.dayOfYear_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dayOfYear_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dayOfYear_string)");
        let days_string = roots.days_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(days_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(days_string)");
        let daysInMonth_string = roots.daysInMonth_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(daysInMonth_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(daysInMonth_string)");
        let daysInWeek_string = roots.daysInWeek_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(daysInWeek_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(daysInWeek_string)");
        let daysInYear_string = roots.daysInYear_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(daysInYear_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(daysInYear_string)");
        let default_string = roots.default_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(default_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(default_string)");
        let defer_string = roots.defer_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(defer_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(defer_string)");
        let Deferred_Module_string = roots.Deferred_Module_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Deferred_Module_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Deferred_Module_string)");
        let defineProperty_string = roots.defineProperty_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(defineProperty_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(defineProperty_string)");
        let deleteProperty_string = roots.deleteProperty_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(deleteProperty_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(deleteProperty_string)");
        let detached_string = roots.detached_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(detached_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(detached_string)");
        let direction_string = roots.direction_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(direction_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(direction_string)");
        let disambiguation_string = roots.disambiguation_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(disambiguation_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(disambiguation_string)");
        let disjunction_string = roots.disjunction_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(disjunction_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(disjunction_string)");
        let disposed_string = roots.disposed_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(disposed_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(disposed_string)");
        let done_string = roots.done_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(done_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(done_string)");
        let dot_brand_string = roots.dot_brand_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dot_brand_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dot_brand_string)");
        let dot_catch_string = roots.dot_catch_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dot_catch_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dot_catch_string)");
        let dot_default_string = roots.dot_default_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dot_default_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dot_default_string)");
        let dot_for_string = roots.dot_for_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dot_for_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dot_for_string)");
        let dot_generator_object_string = roots.dot_generator_object_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dot_generator_object_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dot_generator_object_string)");
        let dot_home_object_string = roots.dot_home_object_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dot_home_object_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dot_home_object_string)");
        let dot_new_target_string = roots.dot_new_target_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dot_new_target_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dot_new_target_string)");
        let dot_repl_result_string = roots.dot_repl_result_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dot_repl_result_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dot_repl_result_string)");
        let dot_result_string = roots.dot_result_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dot_result_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dot_result_string)");
        let dot_static_home_object_string = roots.dot_static_home_object_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dot_static_home_object_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dot_static_home_object_string)");
        let dot_switch_tag_string = roots.dot_switch_tag_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dot_switch_tag_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dot_switch_tag_string)");
        let dot_this_function_string = roots.dot_this_function_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dot_this_function_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dot_this_function_string)");
        let dotAll_string = roots.dotAll_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dotAll_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dotAll_string)");
        let element_string = roots.element_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(element_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(element_string)");
        let epochMilliseconds_string = roots.epochMilliseconds_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(epochMilliseconds_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(epochMilliseconds_string)");
        let epochNanoseconds_string = roots.epochNanoseconds_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(epochNanoseconds_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(epochNanoseconds_string)");
        let era_string = roots.era_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(era_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(era_string)");
        let eraYear_string = roots.eraYear_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(eraYear_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(eraYear_string)");
        let Error_string = roots.Error_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Error_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Error_string)");
        let error_string = roots.error_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(error_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(error_string)");
        let error_to_string = roots.error_to_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(error_to_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(error_to_string)");
        let errors_string = roots.errors_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(errors_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(errors_string)");
        let eval_string = roots.eval_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(eval_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(eval_string)");
        let EvalError_string = roots.EvalError_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(EvalError_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(EvalError_string)");
        let exception_string = roots.exception_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(exception_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(exception_string)");
        let exec_string = roots.exec_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(exec_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(exec_string)");
        let false_string = roots.false_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(false_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(false_string)");
        let fields_string = roots.fields_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(fields_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(fields_string)");
        let FinalizationRegistry_string = roots.FinalizationRegistry_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(FinalizationRegistry_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(FinalizationRegistry_string)");
        let flags_string = roots.flags_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(flags_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(flags_string)");
        let Float16Array_string = roots.Float16Array_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Float16Array_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Float16Array_string)");
        let Float32Array_string = roots.Float32Array_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Float32Array_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Float32Array_string)");
        let Float64Array_string = roots.Float64Array_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Float64Array_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Float64Array_string)");
        let fractionalSecondDigits_string = roots.fractionalSecondDigits_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(fractionalSecondDigits_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(fractionalSecondDigits_string)");
        let from_string = roots.from_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(from_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(from_string)");
        let function_native_code_string = roots.function_native_code_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(function_native_code_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(function_native_code_string)");
        let Function_prototype_apply_string = roots.Function_prototype_apply_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Function_prototype_apply_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Function_prototype_apply_string)");
        let Function_prototype_call_string = roots.Function_prototype_call_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Function_prototype_call_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Function_prototype_call_string)");
        let Function_string = roots.Function_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Function_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Function_string)");
        let function_string = roots.function_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(function_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(function_string)");
        let function_to_string = roots.function_to_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(function_to_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(function_to_string)");
        let Generator_string = roots.Generator_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Generator_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Generator_string)");
        let get_space_string = roots.get_space_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(get_space_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(get_space_string)");
        let get_string = roots.get_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(get_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(get_string)");
        let getOffsetNanosecondsFor_string = roots.getOffsetNanosecondsFor_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(getOffsetNanosecondsFor_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(getOffsetNanosecondsFor_string)");
        let getOwnPropertyDescriptor_string = roots.getOwnPropertyDescriptor_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(getOwnPropertyDescriptor_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(getOwnPropertyDescriptor_string)");
        let getPossibleInstantsFor_string = roots.getPossibleInstantsFor_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(getPossibleInstantsFor_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(getPossibleInstantsFor_string)");
        let getPrototypeOf_string = roots.getPrototypeOf_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(getPrototypeOf_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(getPrototypeOf_string)");
        let getTimeZoneTransition_string = roots.getTimeZoneTransition_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(getTimeZoneTransition_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(getTimeZoneTransition_string)");
        let global_string = roots.global_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(global_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(global_string)");
        let globalThis_string = roots.globalThis_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(globalThis_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(globalThis_string)");
        let groups_string = roots.groups_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(groups_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(groups_string)");
        let growable_string = roots.growable_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(growable_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(growable_string)");
        let has_string = roots.has_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(has_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(has_string)");
        let hasIndices_string = roots.hasIndices_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(hasIndices_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(hasIndices_string)");
        let hour_string = roots.hour_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(hour_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(hour_string)");
        let hours_string = roots.hours_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(hours_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(hours_string)");
        let hoursInDay_string = roots.hoursInDay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(hoursInDay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(hoursInDay_string)");
        let id_string = roots.id_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(id_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(id_string)");
        let ignoreCase_string = roots.ignoreCase_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ignoreCase_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ignoreCase_string)");
        let illegal_access_string = roots.illegal_access_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(illegal_access_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(illegal_access_string)");
        let illegal_argument_string = roots.illegal_argument_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(illegal_argument_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(illegal_argument_string)");
        let immutable_string = roots.immutable_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(immutable_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(immutable_string)");
        let index_string = roots.index_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(index_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(index_string)");
        let indices_string = roots.indices_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(indices_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(indices_string)");
        let Infinity_string = roots.Infinity_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Infinity_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Infinity_string)");
        let infinity_string = roots.infinity_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(infinity_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(infinity_string)");
        let inLeapYear_string = roots.inLeapYear_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(inLeapYear_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(inLeapYear_string)");
        let input_string = roots.input_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(input_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(input_string)");
        let instance_members_initializer_string = roots.instance_members_initializer_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(instance_members_initializer_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(instance_members_initializer_string)");
        let Int16Array_string = roots.Int16Array_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Int16Array_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Int16Array_string)");
        let Int32Array_string = roots.Int32Array_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Int32Array_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Int32Array_string)");
        let Int8Array_string = roots.Int8Array_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Int8Array_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Int8Array_string)");
        let isExtensible_string = roots.isExtensible_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(isExtensible_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(isExtensible_string)");
        let iso8601_string = roots.iso8601_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(iso8601_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(iso8601_string)");
        let isoDay_string = roots.isoDay_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(isoDay_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(isoDay_string)");
        let isoHour_string = roots.isoHour_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(isoHour_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(isoHour_string)");
        let isoMicrosecond_string = roots.isoMicrosecond_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(isoMicrosecond_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(isoMicrosecond_string)");
        let isoMillisecond_string = roots.isoMillisecond_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(isoMillisecond_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(isoMillisecond_string)");
        let isoMinute_string = roots.isoMinute_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(isoMinute_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(isoMinute_string)");
        let isoMonth_string = roots.isoMonth_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(isoMonth_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(isoMonth_string)");
        let isoNanosecond_string = roots.isoNanosecond_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(isoNanosecond_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(isoNanosecond_string)");
        let isoSecond_string = roots.isoSecond_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(isoSecond_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(isoSecond_string)");
        let isoYear_string = roots.isoYear_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(isoYear_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(isoYear_string)");
        let Iterator_string = roots.Iterator_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Iterator_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Iterator_string)");
        let jsMemoryEstimate_string = roots.jsMemoryEstimate_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(jsMemoryEstimate_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(jsMemoryEstimate_string)");
        let jsMemoryRange_string = roots.jsMemoryRange_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(jsMemoryRange_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(jsMemoryRange_string)");
        let keys_string = roots.keys_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(keys_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(keys_string)");
        let largestUnit_string = roots.largestUnit_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(largestUnit_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(largestUnit_string)");
        let last_chunk_handling_string = roots.last_chunk_handling_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(last_chunk_handling_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(last_chunk_handling_string)");
        let lastIndex_string = roots.lastIndex_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(lastIndex_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(lastIndex_string)");
        let let_string = roots.let_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(let_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(let_string)");
        let line_string = roots.line_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(line_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(line_string)");
        let linear_string = roots.linear_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(linear_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(linear_string)");
        let LinkError_string = roots.LinkError_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(LinkError_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(LinkError_string)");
        let long_string = roots.long_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(long_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(long_string)");
        let Map_string = roots.Map_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Map_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Map_string)");
        let MapIterator_string = roots.MapIterator_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(MapIterator_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(MapIterator_string)");
        let max_byte_length_string = roots.max_byte_length_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(max_byte_length_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(max_byte_length_string)");
        let medium_string = roots.medium_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(medium_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(medium_string)");
        let mergeFields_string = roots.mergeFields_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(mergeFields_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(mergeFields_string)");
        let message_string = roots.message_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(message_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(message_string)");
        let meta_string = roots.meta_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(meta_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(meta_string)");
        let microsecond_string = roots.microsecond_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(microsecond_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(microsecond_string)");
        let microseconds_string = roots.microseconds_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(microseconds_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(microseconds_string)");
        let millisecond_string = roots.millisecond_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(millisecond_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(millisecond_string)");
        let milliseconds_string = roots.milliseconds_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(milliseconds_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(milliseconds_string)");
        let minus_Infinity_string = roots.minus_Infinity_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(minus_Infinity_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(minus_Infinity_string)");
        let minute_string = roots.minute_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(minute_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(minute_string)");
        let minutes_string = roots.minutes_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(minutes_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(minutes_string)");
        let Module_string = roots.Module_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Module_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Module_string)");
        let month_string = roots.month_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(month_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(month_string)");
        let monthCode_string = roots.monthCode_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(monthCode_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(monthCode_string)");
        let monthDayFromFields_string = roots.monthDayFromFields_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(monthDayFromFields_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(monthDayFromFields_string)");
        let months_string = roots.months_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(months_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(months_string)");
        let monthsInYear_string = roots.monthsInYear_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(monthsInYear_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(monthsInYear_string)");
        let multiline_string = roots.multiline_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(multiline_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(multiline_string)");
        let NaN_string = roots.NaN_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(NaN_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(NaN_string)");
        let nanosecond_string = roots.nanosecond_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(nanosecond_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(nanosecond_string)");
        let nanoseconds_string = roots.nanoseconds_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(nanoseconds_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(nanoseconds_string)");
        let narrow_string = roots.narrow_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(narrow_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(narrow_string)");
        let native_string = roots.native_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(native_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(native_string)");
        let NFC_string = roots.NFC_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(NFC_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(NFC_string)");
        let NFD_string = roots.NFD_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(NFD_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(NFD_string)");
        let NFKC_string = roots.NFKC_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(NFKC_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(NFKC_string)");
        let NFKD_string = roots.NFKD_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(NFKD_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(NFKD_string)");
        let not_equal_string = roots.not_equal_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(not_equal_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(not_equal_string)");
        let null_string = roots.null_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(null_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(null_string)");
        let null_to_string = roots.null_to_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(null_to_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(null_to_string)");
        let Number_string = roots.Number_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Number_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Number_string)");
        let number_string = roots.number_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(number_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(number_string)");
        let number_to_string = roots.number_to_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(number_to_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(number_to_string)");
        let Object_prototype_string = roots.Object_prototype_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Object_prototype_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Object_prototype_string)");
        let Object_string = roots.Object_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Object_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Object_string)");
        let object_string = roots.object_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(object_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(object_string)");
        let object_to_string = roots.object_to_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(object_to_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(object_to_string)");
        let offset_string = roots.offset_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(offset_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(offset_string)");
        let offsetNanoseconds_string = roots.offsetNanoseconds_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(offsetNanoseconds_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(offsetNanoseconds_string)");
        let ok_string = roots.ok_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ok_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ok_string)");
        let other_string = roots.other_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(other_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(other_string)");
        let overflow_string = roots.overflow_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(overflow_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(overflow_string)");
        let ownKeys_string = roots.ownKeys_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ownKeys_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ownKeys_string)");
        let percent_string = roots.percent_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(percent_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(percent_string)");
        let plainDate_string = roots.plainDate_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(plainDate_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(plainDate_string)");
        let plainTime_string = roots.plainTime_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(plainTime_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(plainTime_string)");
        let position_string = roots.position_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(position_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(position_string)");
        let preventExtensions_string = roots.preventExtensions_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(preventExtensions_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(preventExtensions_string)");
        let private_constructor_string = roots.private_constructor_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(private_constructor_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(private_constructor_string)");
        let Promise_string = roots.Promise_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Promise_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Promise_string)");
        let promise_string = roots.promise_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(promise_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(promise_string)");
        let proto_string = roots.proto_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(proto_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(proto_string)");
        let proxy_string = roots.proxy_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(proxy_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(proxy_string)");
        let Proxy_string = roots.Proxy_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Proxy_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Proxy_string)");
        let query_colon_string = roots.query_colon_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(query_colon_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(query_colon_string)");
        let RangeError_string = roots.RangeError_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(RangeError_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(RangeError_string)");
        let raw_json_string = roots.raw_json_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(raw_json_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(raw_json_string)");
        let raw_string = roots.raw_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(raw_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(raw_string)");
        let read_string = roots.read_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(read_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(read_string)");
        let ReferenceError_string = roots.ReferenceError_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ReferenceError_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ReferenceError_string)");
        let ReflectGet_string = roots.ReflectGet_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ReflectGet_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ReflectGet_string)");
        let ReflectHas_string = roots.ReflectHas_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ReflectHas_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ReflectHas_string)");
        let RegExp_string = roots.RegExp_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(RegExp_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(RegExp_string)");
        let regexp_to_string = roots.regexp_to_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(regexp_to_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(regexp_to_string)");
        let reject_string = roots.reject_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(reject_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(reject_string)");
        let relativeTo_string = roots.relativeTo_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(relativeTo_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(relativeTo_string)");
        let resizable_string = roots.resizable_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(resizable_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(resizable_string)");
        let ResizableArrayBuffer_string = roots.ResizableArrayBuffer_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ResizableArrayBuffer_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ResizableArrayBuffer_string)");
        let return_string = roots.return_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(return_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(return_string)");
        let revoke_string = roots.revoke_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(revoke_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(revoke_string)");
        let roundingIncrement_string = roots.roundingIncrement_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(roundingIncrement_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(roundingIncrement_string)");
        let roundingMode_string = roots.roundingMode_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(roundingMode_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(roundingMode_string)");
        let RuntimeError_string = roots.RuntimeError_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(RuntimeError_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(RuntimeError_string)");
        let Script_string = roots.Script_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Script_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Script_string)");
        let script_string = roots.script_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(script_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(script_string)");
        let second_string = roots.second_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(second_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(second_string)");
        let seconds_string = roots.seconds_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(seconds_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(seconds_string)");
        let sentence_string = roots.sentence_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(sentence_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(sentence_string)");
        let set_space_string = roots.set_space_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(set_space_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(set_space_string)");
        let Set_string = roots.Set_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Set_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Set_string)");
        let set_string = roots.set_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(set_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(set_string)");
        let SetIterator_string = roots.SetIterator_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(SetIterator_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(SetIterator_string)");
        let setPrototypeOf_string = roots.setPrototypeOf_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(setPrototypeOf_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(setPrototypeOf_string)");
        let ShadowRealm_string = roots.ShadowRealm_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(ShadowRealm_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(ShadowRealm_string)");
        let SharedArrayBuffer_string = roots.SharedArrayBuffer_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(SharedArrayBuffer_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(SharedArrayBuffer_string)");
        let short_string = roots.short_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(short_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(short_string)");
        let sign_string = roots.sign_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(sign_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(sign_string)");
        let size_string = roots.size_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(size_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(size_string)");
        let smallestUnit_string = roots.smallestUnit_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(smallestUnit_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(smallestUnit_string)");
        let source_string = roots.source_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(source_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(source_string)");
        let sourceText_string = roots.sourceText_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(sourceText_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(sourceText_string)");
        let stack_string = roots.stack_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(stack_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(stack_string)");
        let stackTraceLimit_string = roots.stackTraceLimit_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(stackTraceLimit_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(stackTraceLimit_string)");
        let static_initializer_string = roots.static_initializer_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(static_initializer_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(static_initializer_string)");
        let sticky_string = roots.sticky_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(sticky_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(sticky_string)");
        let String_string = roots.String_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(String_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(String_string)");
        let string_string = roots.string_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(string_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(string_string)");
        let string_to_string = roots.string_to_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(string_to_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(string_to_string)");
        let suppressed_string = roots.suppressed_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(suppressed_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(suppressed_string)");
        let SuppressedError_string = roots.SuppressedError_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(SuppressedError_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(SuppressedError_string)");
        let SuspendError_string = roots.SuspendError_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(SuspendError_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(SuspendError_string)");
        let Symbol_iterator_string = roots.Symbol_iterator_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Symbol_iterator_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Symbol_iterator_string)");
        let Symbol_match_all_string = roots.Symbol_match_all_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Symbol_match_all_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Symbol_match_all_string)");
        let Symbol_replace_string = roots.Symbol_replace_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Symbol_replace_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Symbol_replace_string)");
        let symbol_species_string = roots.symbol_species_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(symbol_species_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(symbol_species_string)");
        let Symbol_species_string = roots.Symbol_species_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Symbol_species_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Symbol_species_string)");
        let Symbol_split_string = roots.Symbol_split_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Symbol_split_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Symbol_split_string)");
        let Symbol_string = roots.Symbol_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Symbol_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Symbol_string)");
        let symbol_string = roots.symbol_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(symbol_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(symbol_string)");
        let SyntaxError_string = roots.SyntaxError_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(SyntaxError_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(SyntaxError_string)");
        let target_string = roots.target_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(target_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(target_string)");
        let this_string = roots.this_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(this_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(this_string)");
        let throw_string = roots.throw_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(throw_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(throw_string)");
        let timed_out_string = roots.timed_out_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(timed_out_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(timed_out_string)");
        let timeZone_string = roots.timeZone_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(timeZone_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(timeZone_string)");
        let timeZoneId_string = roots.timeZoneId_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(timeZoneId_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(timeZoneId_string)");
        let timeZoneName_string = roots.timeZoneName_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(timeZoneName_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(timeZoneName_string)");
        let toJSON_string = roots.toJSON_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(toJSON_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(toJSON_string)");
        let toString_string = roots.toString_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(toString_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(toString_string)");
        let total_string = roots.total_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(total_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(total_string)");
        let true_string = roots.true_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(true_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(true_string)");
        let TypedArrayLength_string = roots.TypedArrayLength_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(TypedArrayLength_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(TypedArrayLength_string)");
        let TypeError_string = roots.TypeError_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(TypeError_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(TypeError_string)");
        let Uint16Array_string = roots.Uint16Array_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Uint16Array_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Uint16Array_string)");
        let Uint32Array_string = roots.Uint32Array_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Uint32Array_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Uint32Array_string)");
        let Uint8Array_string = roots.Uint8Array_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Uint8Array_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Uint8Array_string)");
        let Uint8ClampedArray_string = roots.Uint8ClampedArray_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(Uint8ClampedArray_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(Uint8ClampedArray_string)");
        let undefined_string = roots.undefined_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(undefined_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(undefined_string)");
        let undefined_to_string = roots.undefined_to_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(undefined_to_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(undefined_to_string)");
        let unicode_string = roots.unicode_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(unicode_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(unicode_string)");
        let unicodeSets_string = roots.unicodeSets_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(unicodeSets_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(unicodeSets_string)");
        let unit_string = roots.unit_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(unit_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(unit_string)");
        let URIError_string = roots.URIError_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(URIError_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(URIError_string)");
        let UTC_string = roots.UTC_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(UTC_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(UTC_string)");
        let WeakMap_string = roots.WeakMap_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(WeakMap_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(WeakMap_string)");
        let WeakRef_string = roots.WeakRef_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(WeakRef_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(WeakRef_string)");
        let WeakSet_string = roots.WeakSet_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(WeakSet_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(WeakSet_string)");
        let WebAssemblyException_string = roots.WebAssemblyException_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(WebAssemblyException_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(WebAssemblyException_string)");
        let WebAssemblyModule_string = roots.WebAssemblyModule_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(WebAssemblyModule_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(WebAssemblyModule_string)");
        let week_string = roots.week_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(week_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(week_string)");
        let weekOfYear_string = roots.weekOfYear_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(weekOfYear_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(weekOfYear_string)");
        let weeks_string = roots.weeks_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(weeks_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(weeks_string)");
        let with_string = roots.with_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(with_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(with_string)");
        let word_string = roots.word_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(word_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(word_string)");
        let written_string = roots.written_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(written_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(written_string)");
        let year_string = roots.year_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(year_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(year_string)");
        let yearMonthFromFields_string = roots.yearMonthFromFields_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(yearMonthFromFields_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(yearMonthFromFields_string)");
        let yearOfWeek_string = roots.yearOfWeek_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(yearOfWeek_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(yearOfWeek_string)");
        let years_string = roots.years_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(years_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(years_string)");
        let not_mapped_symbol = roots.not_mapped_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(not_mapped_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(not_mapped_symbol)");
        let uninitialized_symbol = roots.uninitialized_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(uninitialized_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(uninitialized_symbol)");
        let megamorphic_symbol = roots.megamorphic_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(megamorphic_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(megamorphic_symbol)");
        let elements_transition_symbol = roots.elements_transition_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(elements_transition_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(elements_transition_symbol)");
        let mega_dom_symbol = roots.mega_dom_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(mega_dom_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(mega_dom_symbol)");
        let array_buffer_wasm_memory_symbol = roots.array_buffer_wasm_memory_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(array_buffer_wasm_memory_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(array_buffer_wasm_memory_symbol)");
        let call_site_info_symbol = roots.call_site_info_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(call_site_info_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(call_site_info_symbol)");
        let class_fields_symbol = roots.class_fields_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(class_fields_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(class_fields_symbol)");
        let class_positions_symbol = roots.class_positions_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(class_positions_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(class_positions_symbol)");
        let detached_symbol = roots.detached_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(detached_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(detached_symbol)");
        let error_end_pos_symbol = roots.error_end_pos_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(error_end_pos_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(error_end_pos_symbol)");
        let error_message_symbol = roots.error_message_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(error_message_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(error_message_symbol)");
        let error_script_symbol = roots.error_script_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(error_script_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(error_script_symbol)");
        let error_stack_symbol = roots.error_stack_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(error_stack_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(error_stack_symbol)");
        let error_start_pos_symbol = roots.error_start_pos_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(error_start_pos_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(error_start_pos_symbol)");
        let frozen_symbol = roots.frozen_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(frozen_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(frozen_symbol)");
        let interpreter_trampoline_symbol = roots.interpreter_trampoline_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(interpreter_trampoline_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(interpreter_trampoline_symbol)");
        let native_context_index_symbol = roots.native_context_index_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(native_context_index_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(native_context_index_symbol)");
        let nonextensible_symbol = roots.nonextensible_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(nonextensible_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(nonextensible_symbol)");
        let promise_debug_message_symbol = roots.promise_debug_message_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(promise_debug_message_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(promise_debug_message_symbol)");
        let promise_forwarding_handler_symbol = roots.promise_forwarding_handler_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(promise_forwarding_handler_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(promise_forwarding_handler_symbol)");
        let promise_handled_by_symbol = roots.promise_handled_by_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(promise_handled_by_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(promise_handled_by_symbol)");
        let promise_awaited_by_symbol = roots.promise_awaited_by_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(promise_awaited_by_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(promise_awaited_by_symbol)");
        let regexp_result_regexp_input_symbol = roots.regexp_result_regexp_input_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(regexp_result_regexp_input_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(regexp_result_regexp_input_symbol)");
        let regexp_result_regexp_last_index_symbol = roots.regexp_result_regexp_last_index_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(regexp_result_regexp_last_index_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(regexp_result_regexp_last_index_symbol)");
        let sealed_symbol = roots.sealed_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(sealed_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(sealed_symbol)");
        let template_literal_function_literal_id_symbol = roots.template_literal_function_literal_id_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(template_literal_function_literal_id_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(template_literal_function_literal_id_symbol)");
        let template_literal_slot_id_symbol = roots.template_literal_slot_id_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(template_literal_slot_id_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(template_literal_slot_id_symbol)");
        let wasm_cross_instance_call_symbol = roots.wasm_cross_instance_call_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_cross_instance_call_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_cross_instance_call_symbol)");
        let wasm_exception_tag_symbol = roots.wasm_exception_tag_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_exception_tag_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_exception_tag_symbol)");
        let wasm_exception_values_symbol = roots.wasm_exception_values_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_exception_values_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_exception_values_symbol)");
        let wasm_uncatchable_symbol = roots.wasm_uncatchable_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_uncatchable_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_uncatchable_symbol)");
        let wasm_debug_proxy_cache_symbol = roots.wasm_debug_proxy_cache_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_debug_proxy_cache_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_debug_proxy_cache_symbol)");
        let wasm_debug_proxy_names_symbol = roots.wasm_debug_proxy_names_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_debug_proxy_names_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_debug_proxy_names_symbol)");
        let async_iterator_symbol = roots.async_iterator_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(async_iterator_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(async_iterator_symbol)");
        let intl_fallback_symbol = roots.intl_fallback_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(intl_fallback_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(intl_fallback_symbol)");
        let match_symbol = roots.match_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(match_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(match_symbol)");
        let search_symbol = roots.search_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(search_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(search_symbol)");
        let unscopables_symbol = roots.unscopables_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(unscopables_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(unscopables_symbol)");
        let dispose_symbol = roots.dispose_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(dispose_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(dispose_symbol)");
        let async_dispose_symbol = roots.async_dispose_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(async_dispose_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(async_dispose_symbol)");
        let has_instance_symbol = roots.has_instance_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(has_instance_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(has_instance_symbol)");
        let to_string_tag_symbol = roots.to_string_tag_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(to_string_tag_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(to_string_tag_symbol)");
        let promise_fulfill_reaction_job_task_map = roots.promise_fulfill_reaction_job_task_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(promise_fulfill_reaction_job_task_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(promise_fulfill_reaction_job_task_map)");
        let promise_reject_reaction_job_task_map = roots.promise_reject_reaction_job_task_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(promise_reject_reaction_job_task_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(promise_reject_reaction_job_task_map)");
        let async_resume_task_map = roots.async_resume_task_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(async_resume_task_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(async_resume_task_map)");
        let callable_task_map = roots.callable_task_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(callable_task_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(callable_task_map)");
        let callback_task_map = roots.callback_task_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(callback_task_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(callback_task_map)");
        let promise_resolve_thenable_job_task_map = roots.promise_resolve_thenable_job_task_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(promise_resolve_thenable_job_task_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(promise_resolve_thenable_job_task_map)");
        let access_check_info_map = roots.access_check_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(access_check_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(access_check_info_map)");
        let accessor_pair_map = roots.accessor_pair_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(accessor_pair_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(accessor_pair_map)");
        let aliased_arguments_entry_map = roots.aliased_arguments_entry_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(aliased_arguments_entry_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(aliased_arguments_entry_map)");
        let array_boilerplate_description_map = roots.array_boilerplate_description_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(array_boilerplate_description_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(array_boilerplate_description_map)");
        let async_generator_request_map = roots.async_generator_request_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(async_generator_request_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(async_generator_request_map)");
        let break_point_map = roots.break_point_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(break_point_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(break_point_map)");
        let break_point_info_map = roots.break_point_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(break_point_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(break_point_info_map)");
        let bytecode_wrapper_map = roots.bytecode_wrapper_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(bytecode_wrapper_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(bytecode_wrapper_map)");
        let call_site_info_map = roots.call_site_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(call_site_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(call_site_info_map)");
        let class_boilerplate_map = roots.class_boilerplate_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(class_boilerplate_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(class_boilerplate_map)");
        let class_positions_map = roots.class_positions_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(class_positions_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(class_positions_map)");
        let code_wrapper_map = roots.code_wrapper_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(code_wrapper_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(code_wrapper_map)");
        let debug_script_scope_info_map = roots.debug_script_scope_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(debug_script_scope_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(debug_script_scope_info_map)");
        let enum_cache_map = roots.enum_cache_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(enum_cache_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(enum_cache_map)");
        let error_stack_data_map = roots.error_stack_data_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(error_stack_data_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(error_stack_data_map)");
        let for_in_enumerator_holder_map = roots.for_in_enumerator_holder_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(for_in_enumerator_holder_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(for_in_enumerator_holder_map)");
        let function_template_rare_data_map = roots.function_template_rare_data_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(function_template_rare_data_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(function_template_rare_data_map)");
        let module_request_map = roots.module_request_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(module_request_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(module_request_map)");
        let promise_capability_map = roots.promise_capability_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(promise_capability_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(promise_capability_map)");
        let promise_reaction_map = roots.promise_reaction_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(promise_reaction_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(promise_reaction_map)");
        let property_descriptor_object_map = roots.property_descriptor_object_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(property_descriptor_object_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(property_descriptor_object_map)");
        let prototype_info_map = roots.prototype_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(prototype_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(prototype_info_map)");
        let prototype_shared_closure_info_map = roots.prototype_shared_closure_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(prototype_shared_closure_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(prototype_shared_closure_info_map)");
        let regexp_boilerplate_description_map = roots.regexp_boilerplate_description_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(regexp_boilerplate_description_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(regexp_boilerplate_description_map)");
        let regexp_data_wrapper_map = roots.regexp_data_wrapper_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(regexp_data_wrapper_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(regexp_data_wrapper_map)");
        let script_map = roots.script_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(script_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(script_map)");
        let script_or_module_map = roots.script_or_module_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(script_or_module_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(script_or_module_map)");
        let module_info_entry_map = roots.module_info_entry_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(module_info_entry_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(module_info_entry_map)");
        let stack_frame_info_map = roots.stack_frame_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(stack_frame_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(stack_frame_info_map)");
        let stack_trace_info_map = roots.stack_trace_info_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(stack_trace_info_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(stack_trace_info_map)");
        let template_object_description_map = roots.template_object_description_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(template_object_description_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(template_object_description_map)");
        let tuple2_map = roots.tuple2_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(tuple2_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(tuple2_map)");
        let wasm_exception_tag_map = roots.wasm_exception_tag_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(wasm_exception_tag_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(wasm_exception_tag_map)");
        let allocation_site_map = roots.allocation_site_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(allocation_site_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(allocation_site_map)");
        let constructor_string = roots.constructor_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(constructor_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(constructor_string)");
        let next_string = roots.next_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(next_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(next_string)");
        let resolve_string = roots.resolve_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(resolve_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(resolve_string)");
        let then_string = roots.then_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(then_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(then_string)");
        let valueOf_string = roots.valueOf_string().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(valueOf_string.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(valueOf_string)");
        let iterator_symbol = roots.iterator_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(iterator_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(iterator_symbol)");
        let match_all_symbol = roots.match_all_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(match_all_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(match_all_symbol)");
        let replace_symbol = roots.replace_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(replace_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(replace_symbol)");
        let species_symbol = roots.species_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(species_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(species_symbol)");
        let split_symbol = roots.split_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(split_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(split_symbol)");
        let to_primitive_symbol = roots.to_primitive_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(to_primitive_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(to_primitive_symbol)");
        let is_concat_spreadable_symbol = roots.is_concat_spreadable_symbol().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(is_concat_spreadable_symbol.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(is_concat_spreadable_symbol)");
        let load_handler1_map = roots.load_handler1_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(load_handler1_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(load_handler1_map)");
        let load_handler2_map = roots.load_handler2_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(load_handler2_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(load_handler2_map)");
        let load_handler3_map = roots.load_handler3_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(load_handler3_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(load_handler3_map)");
        let load_handler4_map = roots.load_handler4_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(load_handler4_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(load_handler4_map)");
        let load_handler5_map = roots.load_handler5_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(load_handler5_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(load_handler5_map)");
        let store_handler0_map = roots.store_handler0_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(store_handler0_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(store_handler0_map)");
        let store_handler1_map = roots.store_handler1_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(store_handler1_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(store_handler1_map)");
        let store_handler2_map = roots.store_handler2_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(store_handler2_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(store_handler2_map)");
        let store_handler3_map = roots.store_handler3_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(store_handler3_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(store_handler3_map)");
        let external_map = roots.external_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(external_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(external_map)");
        let message_object_map = roots.message_object_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(message_object_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(message_object_map)");
        let cpp_heap_external_map = roots.cpp_heap_external_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(cpp_heap_external_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(cpp_heap_external_map)");
        let cpp_gc_managed_base_map = roots.cpp_gc_managed_base_map().base.base;
        let _cmp = base_CmpEQImpl_T_T_424_cba87(
            RO_SPACE,
            GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(cpp_gc_managed_base_map.base)),
        );
        rt::check!(_cmp, V8_Fatal, c"RO_SPACE == GetSpaceFromObject(cpp_gc_managed_base_map)");
    }
}

pub static RootsTest_TestReadOnlyRoots_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RootsTest_TestReadOnlyRoots_Test_test_info_() {
    *RootsTest_TestReadOnlyRoots_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4318);
        string::ctor_0(t_1.p(), c"RootsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestReadOnlyRoots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/roots-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/roots-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_4318::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RootsTest_TestReadOnlyRoots_Test>>(TestFactoryImpl::<
                    RootsTest_TestReadOnlyRoots_Test,
                >::internal_new_645ec(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RootsTest_TestReadOnlyRoots_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Applies to objects in mutable root slots; specific slots may point into RO
/// space (e.g. because the slot value may change and only the initial value is
/// in RO space; or, because RO promotion dynamically decides whether to promote
/// the slot value to RO space).
pub unsafe fn CanBeInReadOnlySpace(factory: *mut Factory, object: Handle<Object>) -> bool {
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
    if IsAccessorInfo(object.internal_op_deref_const_2e33d()) {
        return true;
    }
    if IsFunctionTemplateInfo(object.internal_op_deref_const_2e33d()) {
        return true;
    }
    if IsFunctionTemplateRareData(object.internal_op_deref_const_2e33d()) {
        return true;
    }
    if IsSharedFunctionInfo(object.internal_op_deref_const_2e33d()) {
        return true;
    }
    false
}

/// Some mutable roots may initially point to undefined until they are properly
/// initialized.
pub unsafe fn IsUninitializedHole(object: DirectHandle<Object>) -> bool {
    !IsTrustedObject(object.internal_op_deref_const_1a7e3()) && IsUndefined(object.internal_op_deref_const_1a7e3())
}

/// The following tests check that all the roots accessible via public Heap
/// accessors are not in RO_SPACE (with some exceptions, see
/// CanBeInReadOnlySpace).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsTest_TestHeapRootsNotReadOnly_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsTest_TestHeapRootsNotReadOnly_Test_vtable {
    pub destroy: unsafe fn(*mut RootsTest_TestHeapRootsNotReadOnly_Test),
    pub delete: unsafe fn(*mut RootsTest_TestHeapRootsNotReadOnly_Test),
    pub SetUp: unsafe fn(*mut RootsTest_TestHeapRootsNotReadOnly_Test),
    pub TearDown: unsafe fn(*mut RootsTest_TestHeapRootsNotReadOnly_Test),
    pub TestBody: unsafe fn(*mut RootsTest_TestHeapRootsNotReadOnly_Test),
    pub Setup: unsafe fn(*mut RootsTest_TestHeapRootsNotReadOnly_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RootsTest_TestHeapRootsNotReadOnly_Test_VTABLE: rt::Const<(
    rt::VTable<RootsTest_TestHeapRootsNotReadOnly_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RootsTest_TestHeapRootsNotReadOnly_Test_vtable {
        destroy: RootsTest_TestHeapRootsNotReadOnly_Test::dtor,
        delete: |p0| unsafe {
            RootsTest_TestHeapRootsNotReadOnly_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RootsTest_TestHeapRootsNotReadOnly_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RootsTest_TestHeapRootsNotReadOnly_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RootsTest_TestHeapRootsNotReadOnly_Test_VTABLE.0.0.slots as *const rt::Table;
        // The following tests check that all the roots accessible via public Heap
        // accessors are not in RO_SPACE (with some exceptions, see
        // CanBeInReadOnlySpace).
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let heap = Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let arguments_iterator_accessor =
            Handle::<Object>::new_T_172::<AccessorInfo>(Factory::arguments_iterator_accessor(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<AccessorInfo>(
            arguments_iterator_accessor.internal_op_deref_const_2e33d(),
            Heap::arguments_iterator_accessor(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*arguments_iterator_accessor == heap->arguments_iterator_accessor()");
        if IsHeapObject(arguments_iterator_accessor.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, arguments_iterator_accessor)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(arguments_iterator_accessor))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        arguments_iterator_accessor.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*arguments_iterator_accessor))"
            );
        }
        let array_length_accessor =
            Handle::<Object>::new_T_172::<AccessorInfo>(Factory::array_length_accessor(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<AccessorInfo>(
            array_length_accessor.internal_op_deref_const_2e33d(),
            Heap::array_length_accessor(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*array_length_accessor == heap->array_length_accessor()");
        if IsHeapObject(array_length_accessor.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, array_length_accessor)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(array_length_accessor))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        array_length_accessor.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_length_accessor))");
        }
        let bound_function_length_accessor =
            Handle::<Object>::new_T_172::<AccessorInfo>(Factory::bound_function_length_accessor(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<AccessorInfo>(
            bound_function_length_accessor.internal_op_deref_const_2e33d(),
            Heap::bound_function_length_accessor(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*bound_function_length_accessor == heap->bound_function_length_accessor()");
        if IsHeapObject(bound_function_length_accessor.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, bound_function_length_accessor)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(bound_function_length_accessor))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        bound_function_length_accessor.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*bound_function_length_accessor))"
            );
        }
        let bound_function_name_accessor =
            Handle::<Object>::new_T_172::<AccessorInfo>(Factory::bound_function_name_accessor(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<AccessorInfo>(
            bound_function_name_accessor.internal_op_deref_const_2e33d(),
            Heap::bound_function_name_accessor(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*bound_function_name_accessor == heap->bound_function_name_accessor()");
        if IsHeapObject(bound_function_name_accessor.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, bound_function_name_accessor)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(bound_function_name_accessor))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        bound_function_name_accessor.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*bound_function_name_accessor))"
            );
        }
        let function_name_accessor =
            Handle::<Object>::new_T_172::<AccessorInfo>(Factory::function_name_accessor(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<AccessorInfo>(
            function_name_accessor.internal_op_deref_const_2e33d(),
            Heap::function_name_accessor(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*function_name_accessor == heap->function_name_accessor()");
        if IsHeapObject(function_name_accessor.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, function_name_accessor)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(function_name_accessor))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        function_name_accessor.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*function_name_accessor))");
        }
        let function_length_accessor =
            Handle::<Object>::new_T_172::<AccessorInfo>(Factory::function_length_accessor(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<AccessorInfo>(
            function_length_accessor.internal_op_deref_const_2e33d(),
            Heap::function_length_accessor(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*function_length_accessor == heap->function_length_accessor()");
        if IsHeapObject(function_length_accessor.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, function_length_accessor)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(function_length_accessor))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        function_length_accessor.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*function_length_accessor))");
        }
        let function_prototype_accessor =
            Handle::<Object>::new_T_172::<AccessorInfo>(Factory::function_prototype_accessor(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<AccessorInfo>(
            function_prototype_accessor.internal_op_deref_const_2e33d(),
            Heap::function_prototype_accessor(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*function_prototype_accessor == heap->function_prototype_accessor()");
        if IsHeapObject(function_prototype_accessor.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, function_prototype_accessor)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(function_prototype_accessor))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        function_prototype_accessor.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*function_prototype_accessor))"
            );
        }
        let module_namespace_property_accessor =
            Handle::<Object>::new_T_172::<AccessorInfo>(Factory::module_namespace_property_accessor(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<AccessorInfo>(
            module_namespace_property_accessor.internal_op_deref_const_2e33d(),
            Heap::module_namespace_property_accessor(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*module_namespace_property_accessor == heap->module_namespace_property_accessor()"
        );
        if IsHeapObject(module_namespace_property_accessor.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, module_namespace_property_accessor)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                module_namespace_property_accessor,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        module_namespace_property_accessor.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*module_namespace_property_accessor))"
            );
        }
        let string_length_accessor =
            Handle::<Object>::new_T_172::<AccessorInfo>(Factory::string_length_accessor(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<AccessorInfo>(
            string_length_accessor.internal_op_deref_const_2e33d(),
            Heap::string_length_accessor(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*string_length_accessor == heap->string_length_accessor()");
        if IsHeapObject(string_length_accessor.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, string_length_accessor)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(string_length_accessor))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        string_length_accessor.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*string_length_accessor))");
        }
        let value_unavailable_accessor =
            Handle::<Object>::new_T_172::<AccessorInfo>(Factory::value_unavailable_accessor(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<AccessorInfo>(
            value_unavailable_accessor.internal_op_deref_const_2e33d(),
            Heap::value_unavailable_accessor(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*value_unavailable_accessor == heap->value_unavailable_accessor()");
        if IsHeapObject(value_unavailable_accessor.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, value_unavailable_accessor)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(value_unavailable_accessor))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        value_unavailable_accessor.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*value_unavailable_accessor))"
            );
        }
        let wrapped_function_length_accessor =
            Handle::<Object>::new_T_172::<AccessorInfo>(Factory::wrapped_function_length_accessor(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<AccessorInfo>(
            wrapped_function_length_accessor.internal_op_deref_const_2e33d(),
            Heap::wrapped_function_length_accessor(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*wrapped_function_length_accessor == heap->wrapped_function_length_accessor()");
        if IsHeapObject(wrapped_function_length_accessor.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, wrapped_function_length_accessor)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(wrapped_function_length_accessor))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        wrapped_function_length_accessor.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*wrapped_function_length_accessor))"
            );
        }
        let wrapped_function_name_accessor =
            Handle::<Object>::new_T_172::<AccessorInfo>(Factory::wrapped_function_name_accessor(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<AccessorInfo>(
            wrapped_function_name_accessor.internal_op_deref_const_2e33d(),
            Heap::wrapped_function_name_accessor(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*wrapped_function_name_accessor == heap->wrapped_function_name_accessor()");
        if IsHeapObject(wrapped_function_name_accessor.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, wrapped_function_name_accessor)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(wrapped_function_name_accessor))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        wrapped_function_name_accessor.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*wrapped_function_name_accessor))"
            );
        }
        let lazy_closure_accessor =
            Handle::<Object>::new_T_172::<AccessorInfo>(Factory::lazy_closure_accessor(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<AccessorInfo>(
            lazy_closure_accessor.internal_op_deref_const_2e33d(),
            Heap::lazy_closure_accessor(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*lazy_closure_accessor == heap->lazy_closure_accessor()");
        if IsHeapObject(lazy_closure_accessor.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, lazy_closure_accessor)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(lazy_closure_accessor))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        lazy_closure_accessor.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*lazy_closure_accessor))");
        }
        let empty_script = Handle::<Object>::new_T_172::<Script>(Factory::empty_script(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<Script>(
            empty_script.internal_op_deref_const_2e33d(),
            Heap::empty_script(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*empty_script == heap->empty_script()");
        if IsHeapObject(empty_script.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, empty_script)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(empty_script))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        empty_script.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*empty_script))");
        }
        let no_elements_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::no_elements_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            no_elements_protector.internal_op_deref_const_2e33d(),
            Heap::no_elements_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*no_elements_protector == heap->no_elements_protector()");
        if IsHeapObject(no_elements_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, no_elements_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(no_elements_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        no_elements_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*no_elements_protector))");
        }
        let mega_dom_protector = Handle::<Object>::new_T_172::<PropertyCell>(Factory::mega_dom_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            mega_dom_protector.internal_op_deref_const_2e33d(),
            Heap::mega_dom_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*mega_dom_protector == heap->mega_dom_protector()");
        if IsHeapObject(mega_dom_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, mega_dom_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(mega_dom_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        mega_dom_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*mega_dom_protector))");
        }
        let no_profiling_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::no_profiling_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            no_profiling_protector.internal_op_deref_const_2e33d(),
            Heap::no_profiling_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*no_profiling_protector == heap->no_profiling_protector()");
        if IsHeapObject(no_profiling_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, no_profiling_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(no_profiling_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        no_profiling_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*no_profiling_protector))");
        }
        let no_undetectable_objects_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::no_undetectable_objects_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            no_undetectable_objects_protector.internal_op_deref_const_2e33d(),
            Heap::no_undetectable_objects_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*no_undetectable_objects_protector == heap->no_undetectable_objects_protector()");
        if IsHeapObject(no_undetectable_objects_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, no_undetectable_objects_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(no_undetectable_objects_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        no_undetectable_objects_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*no_undetectable_objects_protector))"
            );
        }
        let is_concat_spreadable_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::is_concat_spreadable_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            is_concat_spreadable_protector.internal_op_deref_const_2e33d(),
            Heap::is_concat_spreadable_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*is_concat_spreadable_protector == heap->is_concat_spreadable_protector()");
        if IsHeapObject(is_concat_spreadable_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, is_concat_spreadable_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(is_concat_spreadable_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        is_concat_spreadable_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*is_concat_spreadable_protector))"
            );
        }
        let array_species_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::array_species_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            array_species_protector.internal_op_deref_const_2e33d(),
            Heap::array_species_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*array_species_protector == heap->array_species_protector()");
        if IsHeapObject(array_species_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, array_species_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(array_species_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        array_species_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_species_protector))");
        }
        let typed_array_species_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::typed_array_species_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            typed_array_species_protector.internal_op_deref_const_2e33d(),
            Heap::typed_array_species_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*typed_array_species_protector == heap->typed_array_species_protector()");
        if IsHeapObject(typed_array_species_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, typed_array_species_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(typed_array_species_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        typed_array_species_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*typed_array_species_protector))"
            );
        }
        let no_date_time_configuration_change_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::no_date_time_configuration_change_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            no_date_time_configuration_change_protector.internal_op_deref_const_2e33d(),
            Heap::no_date_time_configuration_change_protector(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*no_date_time_configuration_change_protector == heap->no_date_time_configuration_change_protector()"
        );
        if IsHeapObject(no_date_time_configuration_change_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, no_date_time_configuration_change_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                no_date_time_configuration_change_protector,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        no_date_time_configuration_change_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*no_date_time_configuration_change_protector))"
            );
        }
        let promise_species_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::promise_species_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            promise_species_protector.internal_op_deref_const_2e33d(),
            Heap::promise_species_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*promise_species_protector == heap->promise_species_protector()");
        if IsHeapObject(promise_species_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, promise_species_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(promise_species_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        promise_species_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_species_protector))");
        }
        let regexp_species_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::regexp_species_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            regexp_species_protector.internal_op_deref_const_2e33d(),
            Heap::regexp_species_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*regexp_species_protector == heap->regexp_species_protector()");
        if IsHeapObject(regexp_species_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, regexp_species_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(regexp_species_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        regexp_species_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*regexp_species_protector))");
        }
        let string_length_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::string_length_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            string_length_protector.internal_op_deref_const_2e33d(),
            Heap::string_length_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*string_length_protector == heap->string_length_protector()");
        if IsHeapObject(string_length_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, string_length_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(string_length_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        string_length_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*string_length_protector))");
        }
        let array_iterator_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::array_iterator_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            array_iterator_protector.internal_op_deref_const_2e33d(),
            Heap::array_iterator_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*array_iterator_protector == heap->array_iterator_protector()");
        if IsHeapObject(array_iterator_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, array_iterator_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(array_iterator_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        array_iterator_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_iterator_protector))");
        }
        let array_buffer_detaching_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::array_buffer_detaching_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            array_buffer_detaching_protector.internal_op_deref_const_2e33d(),
            Heap::array_buffer_detaching_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*array_buffer_detaching_protector == heap->array_buffer_detaching_protector()");
        if IsHeapObject(array_buffer_detaching_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, array_buffer_detaching_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(array_buffer_detaching_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        array_buffer_detaching_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_buffer_detaching_protector))"
            );
        }
        let array_buffer_mutable_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::array_buffer_mutable_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            array_buffer_mutable_protector.internal_op_deref_const_2e33d(),
            Heap::array_buffer_mutable_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*array_buffer_mutable_protector == heap->array_buffer_mutable_protector()");
        if IsHeapObject(array_buffer_mutable_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, array_buffer_mutable_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(array_buffer_mutable_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        array_buffer_mutable_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_buffer_mutable_protector))"
            );
        }
        let promise_hook_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::promise_hook_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            promise_hook_protector.internal_op_deref_const_2e33d(),
            Heap::promise_hook_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*promise_hook_protector == heap->promise_hook_protector()");
        if IsHeapObject(promise_hook_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, promise_hook_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(promise_hook_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        promise_hook_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_hook_protector))");
        }
        let promise_resolve_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::promise_resolve_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            promise_resolve_protector.internal_op_deref_const_2e33d(),
            Heap::promise_resolve_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*promise_resolve_protector == heap->promise_resolve_protector()");
        if IsHeapObject(promise_resolve_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, promise_resolve_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(promise_resolve_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        promise_resolve_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_resolve_protector))");
        }
        let map_iterator_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::map_iterator_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            map_iterator_protector.internal_op_deref_const_2e33d(),
            Heap::map_iterator_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*map_iterator_protector == heap->map_iterator_protector()");
        if IsHeapObject(map_iterator_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, map_iterator_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(map_iterator_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        map_iterator_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*map_iterator_protector))");
        }
        let promise_then_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::promise_then_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            promise_then_protector.internal_op_deref_const_2e33d(),
            Heap::promise_then_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*promise_then_protector == heap->promise_then_protector()");
        if IsHeapObject(promise_then_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, promise_then_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(promise_then_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        promise_then_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_then_protector))");
        }
        let set_iterator_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::set_iterator_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            set_iterator_protector.internal_op_deref_const_2e33d(),
            Heap::set_iterator_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*set_iterator_protector == heap->set_iterator_protector()");
        if IsHeapObject(set_iterator_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, set_iterator_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(set_iterator_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        set_iterator_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*set_iterator_protector))");
        }
        let string_iterator_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::string_iterator_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            string_iterator_protector.internal_op_deref_const_2e33d(),
            Heap::string_iterator_protector(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*string_iterator_protector == heap->string_iterator_protector()");
        if IsHeapObject(string_iterator_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, string_iterator_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(string_iterator_protector))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        string_iterator_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*string_iterator_protector))");
        }
        let string_wrapper_to_primitive_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::string_wrapper_to_primitive_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            string_wrapper_to_primitive_protector.internal_op_deref_const_2e33d(),
            Heap::string_wrapper_to_primitive_protector(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*string_wrapper_to_primitive_protector == heap->string_wrapper_to_primitive_protector()"
        );
        if IsHeapObject(string_wrapper_to_primitive_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, string_wrapper_to_primitive_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                string_wrapper_to_primitive_protector,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        string_wrapper_to_primitive_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*string_wrapper_to_primitive_protector))"
            );
        }
        let number_string_not_regexp_like_protector =
            Handle::<Object>::new_T_172::<PropertyCell>(Factory::number_string_not_regexp_like_protector(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<PropertyCell>(
            number_string_not_regexp_like_protector.internal_op_deref_const_2e33d(),
            Heap::number_string_not_regexp_like_protector(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*number_string_not_regexp_like_protector == heap->number_string_not_regexp_like_protector()"
        );
        if IsHeapObject(number_string_not_regexp_like_protector.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, number_string_not_regexp_like_protector)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                number_string_not_regexp_like_protector,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        number_string_not_regexp_like_protector.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*number_string_not_regexp_like_protector))"
            );
        }
        let string_split_cache = Handle::<Object>::new_T_172::<FixedArray>(Factory::string_split_cache(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<FixedArray>(
            string_split_cache.internal_op_deref_const_2e33d(),
            Heap::string_split_cache(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*string_split_cache == heap->string_split_cache()");
        if IsHeapObject(string_split_cache.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, string_split_cache)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(string_split_cache))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        string_split_cache.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*string_split_cache))");
        }
        let regexp_multiple_cache = Handle::<Object>::new_T_172::<FixedArray>(Factory::regexp_multiple_cache(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<FixedArray>(
            regexp_multiple_cache.internal_op_deref_const_2e33d(),
            Heap::regexp_multiple_cache(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*regexp_multiple_cache == heap->regexp_multiple_cache()");
        if IsHeapObject(regexp_multiple_cache.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, regexp_multiple_cache)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(regexp_multiple_cache))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        regexp_multiple_cache.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*regexp_multiple_cache))");
        }
        let regexp_match_global_atom_cache =
            Handle::<Object>::new_T_172::<FixedArray>(Factory::regexp_match_global_atom_cache(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<FixedArray>(
            regexp_match_global_atom_cache.internal_op_deref_const_2e33d(),
            Heap::regexp_match_global_atom_cache(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*regexp_match_global_atom_cache == heap->regexp_match_global_atom_cache()");
        if IsHeapObject(regexp_match_global_atom_cache.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, regexp_match_global_atom_cache)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(regexp_match_global_atom_cache))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        regexp_match_global_atom_cache.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*regexp_match_global_atom_cache))"
            );
        }
        let builtins_constants_table =
            Handle::<Object>::new_T_172::<FixedArray>(Factory::builtins_constants_table(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<FixedArray>(
            builtins_constants_table.internal_op_deref_const_2e33d(),
            Heap::builtins_constants_table(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*builtins_constants_table == heap->builtins_constants_table()");
        if IsHeapObject(builtins_constants_table.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, builtins_constants_table)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(builtins_constants_table))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        builtins_constants_table.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*builtins_constants_table))");
        }
        let source_text_module_execute_async_module_fulfilled_sfi = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::source_text_module_execute_async_module_fulfilled_sfi(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            source_text_module_execute_async_module_fulfilled_sfi.internal_op_deref_const_2e33d(),
            Heap::source_text_module_execute_async_module_fulfilled_sfi(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*source_text_module_execute_async_module_fulfilled_sfi == heap->source_text_module_execute_async_module_fulfilled_sfi()");
        if IsHeapObject(source_text_module_execute_async_module_fulfilled_sfi.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, source_text_module_execute_async_module_fulfilled_sfi)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                source_text_module_execute_async_module_fulfilled_sfi,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        source_text_module_execute_async_module_fulfilled_sfi.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*source_text_module_execute_async_module_fulfilled_sfi))");
        }
        let source_text_module_execute_async_module_rejected_sfi = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::source_text_module_execute_async_module_rejected_sfi(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            source_text_module_execute_async_module_rejected_sfi.internal_op_deref_const_2e33d(),
            Heap::source_text_module_execute_async_module_rejected_sfi(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*source_text_module_execute_async_module_rejected_sfi == heap->source_text_module_execute_async_module_rejected_sfi()");
        if IsHeapObject(source_text_module_execute_async_module_rejected_sfi.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, source_text_module_execute_async_module_rejected_sfi)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                source_text_module_execute_async_module_rejected_sfi,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        source_text_module_execute_async_module_rejected_sfi.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*source_text_module_execute_async_module_rejected_sfi))");
        }
        let async_disposable_stack_on_fulfilled_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::async_disposable_stack_on_fulfilled_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            async_disposable_stack_on_fulfilled_shared_fun.internal_op_deref_const_2e33d(),
            Heap::async_disposable_stack_on_fulfilled_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*async_disposable_stack_on_fulfilled_shared_fun == heap->async_disposable_stack_on_fulfilled_shared_fun()");
        if IsHeapObject(async_disposable_stack_on_fulfilled_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, async_disposable_stack_on_fulfilled_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                async_disposable_stack_on_fulfilled_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        async_disposable_stack_on_fulfilled_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_disposable_stack_on_fulfilled_shared_fun))"
            );
        }
        let async_disposable_stack_on_rejected_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::async_disposable_stack_on_rejected_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            async_disposable_stack_on_rejected_shared_fun.internal_op_deref_const_2e33d(),
            Heap::async_disposable_stack_on_rejected_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*async_disposable_stack_on_rejected_shared_fun == heap->async_disposable_stack_on_rejected_shared_fun()"
        );
        if IsHeapObject(async_disposable_stack_on_rejected_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, async_disposable_stack_on_rejected_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                async_disposable_stack_on_rejected_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        async_disposable_stack_on_rejected_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_disposable_stack_on_rejected_shared_fun))"
            );
        }
        let async_dispose_from_sync_dispose_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::async_dispose_from_sync_dispose_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            async_dispose_from_sync_dispose_shared_fun.internal_op_deref_const_2e33d(),
            Heap::async_dispose_from_sync_dispose_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*async_dispose_from_sync_dispose_shared_fun == heap->async_dispose_from_sync_dispose_shared_fun()"
        );
        if IsHeapObject(async_dispose_from_sync_dispose_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, async_dispose_from_sync_dispose_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                async_dispose_from_sync_dispose_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        async_dispose_from_sync_dispose_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_dispose_from_sync_dispose_shared_fun))"
            );
        }
        let proxy_revoke_shared_fun =
            Handle::<Object>::new_T_172::<SharedFunctionInfo>(Factory::proxy_revoke_shared_fun(factory));
        let _cmp = CmpEQImpl_ee2b(
            proxy_revoke_shared_fun.internal_op_deref_const_2e33d(),
            Heap::proxy_revoke_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*proxy_revoke_shared_fun == heap->proxy_revoke_shared_fun()");
        if IsHeapObject(proxy_revoke_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, proxy_revoke_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(proxy_revoke_shared_fun))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        proxy_revoke_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*proxy_revoke_shared_fun))");
        }
        let async_from_sync_iterator_close_sync_and_rethrow_shared_fun =
            Handle::<Object>::new_T_172::<SharedFunctionInfo>(
                Factory::async_from_sync_iterator_close_sync_and_rethrow_shared_fun(factory),
            );
        let _cmp = CmpEQImpl_ee2b(
            async_from_sync_iterator_close_sync_and_rethrow_shared_fun.internal_op_deref_const_2e33d(),
            Heap::async_from_sync_iterator_close_sync_and_rethrow_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*async_from_sync_iterator_close_sync_and_rethrow_shared_fun == heap->async_from_sync_iterator_close_sync_and_rethrow_shared_fun()");
        if IsHeapObject(async_from_sync_iterator_close_sync_and_rethrow_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, async_from_sync_iterator_close_sync_and_rethrow_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                async_from_sync_iterator_close_sync_and_rethrow_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        async_from_sync_iterator_close_sync_and_rethrow_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_from_sync_iterator_close_sync_and_rethrow_shared_fun))");
        }
        let async_function_await_reject_closure_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::async_function_await_reject_closure_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            async_function_await_reject_closure_shared_fun.internal_op_deref_const_2e33d(),
            Heap::async_function_await_reject_closure_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*async_function_await_reject_closure_shared_fun == heap->async_function_await_reject_closure_shared_fun()");
        if IsHeapObject(async_function_await_reject_closure_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, async_function_await_reject_closure_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                async_function_await_reject_closure_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        async_function_await_reject_closure_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_function_await_reject_closure_shared_fun))"
            );
        }
        let async_function_await_resolve_closure_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::async_function_await_resolve_closure_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            async_function_await_resolve_closure_shared_fun.internal_op_deref_const_2e33d(),
            Heap::async_function_await_resolve_closure_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*async_function_await_resolve_closure_shared_fun == heap->async_function_await_resolve_closure_shared_fun()");
        if IsHeapObject(async_function_await_resolve_closure_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, async_function_await_resolve_closure_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                async_function_await_resolve_closure_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        async_function_await_resolve_closure_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_function_await_resolve_closure_shared_fun))"
            );
        }
        let async_generator_await_reject_closure_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::async_generator_await_reject_closure_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            async_generator_await_reject_closure_shared_fun.internal_op_deref_const_2e33d(),
            Heap::async_generator_await_reject_closure_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*async_generator_await_reject_closure_shared_fun == heap->async_generator_await_reject_closure_shared_fun()");
        if IsHeapObject(async_generator_await_reject_closure_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, async_generator_await_reject_closure_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                async_generator_await_reject_closure_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        async_generator_await_reject_closure_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_generator_await_reject_closure_shared_fun))"
            );
        }
        let async_generator_await_resolve_closure_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::async_generator_await_resolve_closure_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            async_generator_await_resolve_closure_shared_fun.internal_op_deref_const_2e33d(),
            Heap::async_generator_await_resolve_closure_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*async_generator_await_resolve_closure_shared_fun == heap->async_generator_await_resolve_closure_shared_fun()");
        if IsHeapObject(async_generator_await_resolve_closure_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, async_generator_await_resolve_closure_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                async_generator_await_resolve_closure_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        async_generator_await_resolve_closure_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_generator_await_resolve_closure_shared_fun))"
            );
        }
        let async_generator_yield_with_await_resolve_closure_shared_fun =
            Handle::<Object>::new_T_172::<SharedFunctionInfo>(
                Factory::async_generator_yield_with_await_resolve_closure_shared_fun(factory),
            );
        let _cmp = CmpEQImpl_ee2b(
            async_generator_yield_with_await_resolve_closure_shared_fun.internal_op_deref_const_2e33d(),
            Heap::async_generator_yield_with_await_resolve_closure_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*async_generator_yield_with_await_resolve_closure_shared_fun == heap->async_generator_yield_with_await_resolve_closure_shared_fun()");
        if IsHeapObject(async_generator_yield_with_await_resolve_closure_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, async_generator_yield_with_await_resolve_closure_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                async_generator_yield_with_await_resolve_closure_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        async_generator_yield_with_await_resolve_closure_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_generator_yield_with_await_resolve_closure_shared_fun))");
        }
        let async_generator_return_closed_resolve_closure_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::async_generator_return_closed_resolve_closure_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            async_generator_return_closed_resolve_closure_shared_fun.internal_op_deref_const_2e33d(),
            Heap::async_generator_return_closed_resolve_closure_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*async_generator_return_closed_resolve_closure_shared_fun == heap->async_generator_return_closed_resolve_closure_shared_fun()");
        if IsHeapObject(async_generator_return_closed_resolve_closure_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, async_generator_return_closed_resolve_closure_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                async_generator_return_closed_resolve_closure_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        async_generator_return_closed_resolve_closure_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_generator_return_closed_resolve_closure_shared_fun))");
        }
        let async_generator_return_closed_reject_closure_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::async_generator_return_closed_reject_closure_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            async_generator_return_closed_reject_closure_shared_fun.internal_op_deref_const_2e33d(),
            Heap::async_generator_return_closed_reject_closure_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*async_generator_return_closed_reject_closure_shared_fun == heap->async_generator_return_closed_reject_closure_shared_fun()");
        if IsHeapObject(async_generator_return_closed_reject_closure_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, async_generator_return_closed_reject_closure_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                async_generator_return_closed_reject_closure_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        async_generator_return_closed_reject_closure_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_generator_return_closed_reject_closure_shared_fun))");
        }
        let async_generator_return_resolve_closure_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::async_generator_return_resolve_closure_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            async_generator_return_resolve_closure_shared_fun.internal_op_deref_const_2e33d(),
            Heap::async_generator_return_resolve_closure_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*async_generator_return_resolve_closure_shared_fun == heap->async_generator_return_resolve_closure_shared_fun()");
        if IsHeapObject(async_generator_return_resolve_closure_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, async_generator_return_resolve_closure_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                async_generator_return_resolve_closure_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        async_generator_return_resolve_closure_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_generator_return_resolve_closure_shared_fun))"
            );
        }
        let async_iterator_value_unwrap_shared_fun =
            Handle::<Object>::new_T_172::<SharedFunctionInfo>(Factory::async_iterator_value_unwrap_shared_fun(factory));
        let _cmp = CmpEQImpl_ee2b(
            async_iterator_value_unwrap_shared_fun.internal_op_deref_const_2e33d(),
            Heap::async_iterator_value_unwrap_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*async_iterator_value_unwrap_shared_fun == heap->async_iterator_value_unwrap_shared_fun()"
        );
        if IsHeapObject(async_iterator_value_unwrap_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, async_iterator_value_unwrap_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                async_iterator_value_unwrap_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        async_iterator_value_unwrap_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_iterator_value_unwrap_shared_fun))"
            );
        }
        let array_from_async_array_like_on_fulfilled_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::array_from_async_array_like_on_fulfilled_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            array_from_async_array_like_on_fulfilled_shared_fun.internal_op_deref_const_2e33d(),
            Heap::array_from_async_array_like_on_fulfilled_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*array_from_async_array_like_on_fulfilled_shared_fun == heap->array_from_async_array_like_on_fulfilled_shared_fun()");
        if IsHeapObject(array_from_async_array_like_on_fulfilled_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, array_from_async_array_like_on_fulfilled_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                array_from_async_array_like_on_fulfilled_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        array_from_async_array_like_on_fulfilled_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_from_async_array_like_on_fulfilled_shared_fun))");
        }
        let array_from_async_array_like_on_rejected_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::array_from_async_array_like_on_rejected_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            array_from_async_array_like_on_rejected_shared_fun.internal_op_deref_const_2e33d(),
            Heap::array_from_async_array_like_on_rejected_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*array_from_async_array_like_on_rejected_shared_fun == heap->array_from_async_array_like_on_rejected_shared_fun()");
        if IsHeapObject(array_from_async_array_like_on_rejected_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, array_from_async_array_like_on_rejected_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                array_from_async_array_like_on_rejected_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        array_from_async_array_like_on_rejected_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_from_async_array_like_on_rejected_shared_fun))");
        }
        let array_from_async_iterable_on_fulfilled_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::array_from_async_iterable_on_fulfilled_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            array_from_async_iterable_on_fulfilled_shared_fun.internal_op_deref_const_2e33d(),
            Heap::array_from_async_iterable_on_fulfilled_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*array_from_async_iterable_on_fulfilled_shared_fun == heap->array_from_async_iterable_on_fulfilled_shared_fun()");
        if IsHeapObject(array_from_async_iterable_on_fulfilled_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, array_from_async_iterable_on_fulfilled_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                array_from_async_iterable_on_fulfilled_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        array_from_async_iterable_on_fulfilled_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_from_async_iterable_on_fulfilled_shared_fun))"
            );
        }
        let array_from_async_iterable_on_rejected_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::array_from_async_iterable_on_rejected_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            array_from_async_iterable_on_rejected_shared_fun.internal_op_deref_const_2e33d(),
            Heap::array_from_async_iterable_on_rejected_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*array_from_async_iterable_on_rejected_shared_fun == heap->array_from_async_iterable_on_rejected_shared_fun()");
        if IsHeapObject(array_from_async_iterable_on_rejected_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, array_from_async_iterable_on_rejected_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                array_from_async_iterable_on_rejected_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        array_from_async_iterable_on_rejected_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*array_from_async_iterable_on_rejected_shared_fun))"
            );
        }
        let promise_capability_default_resolve_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::promise_capability_default_resolve_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            promise_capability_default_resolve_shared_fun.internal_op_deref_const_2e33d(),
            Heap::promise_capability_default_resolve_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*promise_capability_default_resolve_shared_fun == heap->promise_capability_default_resolve_shared_fun()"
        );
        if IsHeapObject(promise_capability_default_resolve_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, promise_capability_default_resolve_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                promise_capability_default_resolve_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        promise_capability_default_resolve_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_capability_default_resolve_shared_fun))"
            );
        }
        let promise_capability_default_reject_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::promise_capability_default_reject_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            promise_capability_default_reject_shared_fun.internal_op_deref_const_2e33d(),
            Heap::promise_capability_default_reject_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*promise_capability_default_reject_shared_fun == heap->promise_capability_default_reject_shared_fun()"
        );
        if IsHeapObject(promise_capability_default_reject_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, promise_capability_default_reject_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                promise_capability_default_reject_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        promise_capability_default_reject_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_capability_default_reject_shared_fun))"
            );
        }
        let promise_get_capabilities_executor_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::promise_get_capabilities_executor_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            promise_get_capabilities_executor_shared_fun.internal_op_deref_const_2e33d(),
            Heap::promise_get_capabilities_executor_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*promise_get_capabilities_executor_shared_fun == heap->promise_get_capabilities_executor_shared_fun()"
        );
        if IsHeapObject(promise_get_capabilities_executor_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, promise_get_capabilities_executor_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                promise_get_capabilities_executor_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        promise_get_capabilities_executor_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_get_capabilities_executor_shared_fun))"
            );
        }
        let promise_all_settled_resolve_element_closure_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::promise_all_settled_resolve_element_closure_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            promise_all_settled_resolve_element_closure_shared_fun.internal_op_deref_const_2e33d(),
            Heap::promise_all_settled_resolve_element_closure_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*promise_all_settled_resolve_element_closure_shared_fun == heap->promise_all_settled_resolve_element_closure_shared_fun()");
        if IsHeapObject(promise_all_settled_resolve_element_closure_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, promise_all_settled_resolve_element_closure_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                promise_all_settled_resolve_element_closure_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        promise_all_settled_resolve_element_closure_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_all_settled_resolve_element_closure_shared_fun))");
        }
        let promise_all_settled_reject_element_closure_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::promise_all_settled_reject_element_closure_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            promise_all_settled_reject_element_closure_shared_fun.internal_op_deref_const_2e33d(),
            Heap::promise_all_settled_reject_element_closure_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*promise_all_settled_reject_element_closure_shared_fun == heap->promise_all_settled_reject_element_closure_shared_fun()");
        if IsHeapObject(promise_all_settled_reject_element_closure_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, promise_all_settled_reject_element_closure_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                promise_all_settled_reject_element_closure_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        promise_all_settled_reject_element_closure_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_all_settled_reject_element_closure_shared_fun))");
        }
        let promise_all_resolve_element_closure_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::promise_all_resolve_element_closure_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            promise_all_resolve_element_closure_shared_fun.internal_op_deref_const_2e33d(),
            Heap::promise_all_resolve_element_closure_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*promise_all_resolve_element_closure_shared_fun == heap->promise_all_resolve_element_closure_shared_fun()");
        if IsHeapObject(promise_all_resolve_element_closure_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, promise_all_resolve_element_closure_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                promise_all_resolve_element_closure_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        promise_all_resolve_element_closure_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_all_resolve_element_closure_shared_fun))"
            );
        }
        let promise_any_reject_element_closure_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::promise_any_reject_element_closure_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            promise_any_reject_element_closure_shared_fun.internal_op_deref_const_2e33d(),
            Heap::promise_any_reject_element_closure_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*promise_any_reject_element_closure_shared_fun == heap->promise_any_reject_element_closure_shared_fun()"
        );
        if IsHeapObject(promise_any_reject_element_closure_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, promise_any_reject_element_closure_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                promise_any_reject_element_closure_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        promise_any_reject_element_closure_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_any_reject_element_closure_shared_fun))"
            );
        }
        let promise_thrower_finally_shared_fun =
            Handle::<Object>::new_T_172::<SharedFunctionInfo>(Factory::promise_thrower_finally_shared_fun(factory));
        let _cmp = CmpEQImpl_ee2b(
            promise_thrower_finally_shared_fun.internal_op_deref_const_2e33d(),
            Heap::promise_thrower_finally_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*promise_thrower_finally_shared_fun == heap->promise_thrower_finally_shared_fun()"
        );
        if IsHeapObject(promise_thrower_finally_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, promise_thrower_finally_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                promise_thrower_finally_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        promise_thrower_finally_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_thrower_finally_shared_fun))"
            );
        }
        let promise_value_thunk_finally_shared_fun =
            Handle::<Object>::new_T_172::<SharedFunctionInfo>(Factory::promise_value_thunk_finally_shared_fun(factory));
        let _cmp = CmpEQImpl_ee2b(
            promise_value_thunk_finally_shared_fun.internal_op_deref_const_2e33d(),
            Heap::promise_value_thunk_finally_shared_fun(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*promise_value_thunk_finally_shared_fun == heap->promise_value_thunk_finally_shared_fun()"
        );
        if IsHeapObject(promise_value_thunk_finally_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, promise_value_thunk_finally_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                promise_value_thunk_finally_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        promise_value_thunk_finally_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_value_thunk_finally_shared_fun))"
            );
        }
        let promise_then_finally_shared_fun =
            Handle::<Object>::new_T_172::<SharedFunctionInfo>(Factory::promise_then_finally_shared_fun(factory));
        let _cmp = CmpEQImpl_ee2b(
            promise_then_finally_shared_fun.internal_op_deref_const_2e33d(),
            Heap::promise_then_finally_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*promise_then_finally_shared_fun == heap->promise_then_finally_shared_fun()");
        if IsHeapObject(promise_then_finally_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, promise_then_finally_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(promise_then_finally_shared_fun))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        promise_then_finally_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_then_finally_shared_fun))"
            );
        }
        let promise_catch_finally_shared_fun =
            Handle::<Object>::new_T_172::<SharedFunctionInfo>(Factory::promise_catch_finally_shared_fun(factory));
        let _cmp = CmpEQImpl_ee2b(
            promise_catch_finally_shared_fun.internal_op_deref_const_2e33d(),
            Heap::promise_catch_finally_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*promise_catch_finally_shared_fun == heap->promise_catch_finally_shared_fun()");
        if IsHeapObject(promise_catch_finally_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, promise_catch_finally_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(promise_catch_finally_shared_fun))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        promise_catch_finally_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*promise_catch_finally_shared_fun))"
            );
        }
        let shadow_realm_import_value_fulfilled_shared_fun = Handle::<Object>::new_T_172::<SharedFunctionInfo>(
            Factory::shadow_realm_import_value_fulfilled_shared_fun(factory),
        );
        let _cmp = CmpEQImpl_ee2b(
            shadow_realm_import_value_fulfilled_shared_fun.internal_op_deref_const_2e33d(),
            Heap::shadow_realm_import_value_fulfilled_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*shadow_realm_import_value_fulfilled_shared_fun == heap->shadow_realm_import_value_fulfilled_shared_fun()");
        if IsHeapObject(shadow_realm_import_value_fulfilled_shared_fun.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, shadow_realm_import_value_fulfilled_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                shadow_realm_import_value_fulfilled_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        shadow_realm_import_value_fulfilled_shared_fun.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*shadow_realm_import_value_fulfilled_shared_fun))"
            );
        }
        let async_iterator_prototype_async_dispose_resolve_closure_shared_fun =
            Handle::<Object>::new_T_172::<SharedFunctionInfo>(
                Factory::async_iterator_prototype_async_dispose_resolve_closure_shared_fun(factory),
            );
        let _cmp = CmpEQImpl_ee2b(
            async_iterator_prototype_async_dispose_resolve_closure_shared_fun.internal_op_deref_const_2e33d(),
            Heap::async_iterator_prototype_async_dispose_resolve_closure_shared_fun(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*async_iterator_prototype_async_dispose_resolve_closure_shared_fun == heap->async_iterator_prototype_async_dispose_resolve_closure_shared_fun()");
        if IsHeapObject(
            async_iterator_prototype_async_dispose_resolve_closure_shared_fun.internal_op_deref_const_2e33d(),
        ) && !CanBeInReadOnlySpace(factory, async_iterator_prototype_async_dispose_resolve_closure_shared_fun)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                async_iterator_prototype_async_dispose_resolve_closure_shared_fun,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        async_iterator_prototype_async_dispose_resolve_closure_shared_fun
                            .internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*async_iterator_prototype_async_dispose_resolve_closure_shared_fun))");
        }
        let empty_trusted_byte_array =
            Handle::<Object>::new_T_172::<TrustedByteArray>(Factory::empty_trusted_byte_array(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<TrustedByteArray>(
            empty_trusted_byte_array.internal_op_deref_const_2e33d(),
            Heap::empty_trusted_byte_array(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*empty_trusted_byte_array == heap->empty_trusted_byte_array()");
        if IsHeapObject(empty_trusted_byte_array.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, empty_trusted_byte_array)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(empty_trusted_byte_array))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        empty_trusted_byte_array.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*empty_trusted_byte_array))");
        }
        let empty_trusted_fixed_array =
            Handle::<Object>::new_T_172::<TrustedFixedArray>(Factory::empty_trusted_fixed_array(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<TrustedFixedArray>(
            empty_trusted_fixed_array.internal_op_deref_const_2e33d(),
            Heap::empty_trusted_fixed_array(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*empty_trusted_fixed_array == heap->empty_trusted_fixed_array()");
        if IsHeapObject(empty_trusted_fixed_array.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, empty_trusted_fixed_array)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(empty_trusted_fixed_array))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        empty_trusted_fixed_array.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*empty_trusted_fixed_array))");
        }
        let empty_trusted_weak_fixed_array =
            Handle::<Object>::new_T_172::<TrustedWeakFixedArray>(Factory::empty_trusted_weak_fixed_array(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<TrustedWeakFixedArray>(
            empty_trusted_weak_fixed_array.internal_op_deref_const_2e33d(),
            Heap::empty_trusted_weak_fixed_array(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*empty_trusted_weak_fixed_array == heap->empty_trusted_weak_fixed_array()");
        if IsHeapObject(empty_trusted_weak_fixed_array.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, empty_trusted_weak_fixed_array)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(empty_trusted_weak_fixed_array))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        empty_trusted_weak_fixed_array.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*empty_trusted_weak_fixed_array))"
            );
        }
        let empty_protected_fixed_array =
            Handle::<Object>::new_T_172::<ProtectedFixedArray>(Factory::empty_protected_fixed_array(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<ProtectedFixedArray>(
            empty_protected_fixed_array.internal_op_deref_const_2e33d(),
            Heap::empty_protected_fixed_array(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*empty_protected_fixed_array == heap->empty_protected_fixed_array()");
        if IsHeapObject(empty_protected_fixed_array.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, empty_protected_fixed_array)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(empty_protected_fixed_array))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        empty_protected_fixed_array.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*empty_protected_fixed_array))"
            );
        }
        let empty_protected_weak_fixed_array =
            Handle::<Object>::new_T_172::<ProtectedWeakFixedArray>(Factory::empty_protected_weak_fixed_array(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<ProtectedWeakFixedArray>(
            empty_protected_weak_fixed_array.internal_op_deref_const_2e33d(),
            Heap::empty_protected_weak_fixed_array(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*empty_protected_weak_fixed_array == heap->empty_protected_weak_fixed_array()");
        if IsHeapObject(empty_protected_weak_fixed_array.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, empty_protected_weak_fixed_array)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(empty_protected_weak_fixed_array))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        empty_protected_weak_fixed_array.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*empty_protected_weak_fixed_array))"
            );
        }
        let empty_wasm_dispatch_table =
            Handle::<Object>::new_T_172::<WasmDispatchTable>(Factory::empty_wasm_dispatch_table(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<WasmDispatchTable>(
            empty_wasm_dispatch_table.internal_op_deref_const_2e33d(),
            Heap::empty_wasm_dispatch_table(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*empty_wasm_dispatch_table == heap->empty_wasm_dispatch_table()");
        if IsHeapObject(empty_wasm_dispatch_table.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, empty_wasm_dispatch_table)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(empty_wasm_dispatch_table))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        empty_wasm_dispatch_table.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*empty_wasm_dispatch_table))");
        }
        let smi_string_cache = Handle::<Object>::new_T_172::<SmiStringCache>(Factory::smi_string_cache(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<SmiStringCache>(
            smi_string_cache.internal_op_deref_const_2e33d(),
            Heap::smi_string_cache(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*smi_string_cache == heap->smi_string_cache()");
        if IsHeapObject(smi_string_cache.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, smi_string_cache)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(smi_string_cache))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        smi_string_cache.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*smi_string_cache))");
        }
        let double_string_cache =
            Handle::<Object>::new_T_172::<DoubleStringCache>(Factory::double_string_cache(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<DoubleStringCache>(
            double_string_cache.internal_op_deref_const_2e33d(),
            Heap::double_string_cache(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*double_string_cache == heap->double_string_cache()");
        if IsHeapObject(double_string_cache.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, double_string_cache)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(double_string_cache))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        double_string_cache.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*double_string_cache))");
        }
        let regexp_split_cache = Handle::<Object>::new_T_172::<FixedArray>(Factory::regexp_split_cache(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<FixedArray>(
            regexp_split_cache.internal_op_deref_const_2e33d(),
            Heap::regexp_split_cache(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*regexp_split_cache == heap->regexp_split_cache()");
        if IsHeapObject(regexp_split_cache.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, regexp_split_cache)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(regexp_split_cache))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        regexp_split_cache.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*regexp_split_cache))");
        }
        let cached_bigint_divisor = Factory::cached_bigint_divisor(factory);
        let _cmp =
            CmpEQImpl_5af9(cached_bigint_divisor.internal_op_deref_const_2e33d(), Heap::cached_bigint_divisor(heap));
        rt::check!(_cmp, V8_Fatal, c"*cached_bigint_divisor == heap->cached_bigint_divisor()");
        if IsHeapObject(cached_bigint_divisor.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, cached_bigint_divisor)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(cached_bigint_divisor))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        cached_bigint_divisor.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*cached_bigint_divisor))");
        }
        let next_cached_bigint_divisor = Factory::next_cached_bigint_divisor(factory);
        let _cmp = CmpEQImpl_5af9(
            next_cached_bigint_divisor.internal_op_deref_const_2e33d(),
            Heap::next_cached_bigint_divisor(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*next_cached_bigint_divisor == heap->next_cached_bigint_divisor()");
        if IsHeapObject(next_cached_bigint_divisor.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, next_cached_bigint_divisor)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(next_cached_bigint_divisor))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        next_cached_bigint_divisor.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*next_cached_bigint_divisor))"
            );
        }
        let public_symbol_table =
            Handle::<Object>::new_T_172::<RegisteredSymbolTable>(Factory::public_symbol_table(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<RegisteredSymbolTable>(
            public_symbol_table.internal_op_deref_const_2e33d(),
            Heap::public_symbol_table(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*public_symbol_table == heap->public_symbol_table()");
        if IsHeapObject(public_symbol_table.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, public_symbol_table)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(public_symbol_table))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        public_symbol_table.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*public_symbol_table))");
        }
        let api_symbol_table = Handle::<Object>::new_T_172::<RegisteredSymbolTable>(Factory::api_symbol_table(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<RegisteredSymbolTable>(
            api_symbol_table.internal_op_deref_const_2e33d(),
            Heap::api_symbol_table(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*api_symbol_table == heap->api_symbol_table()");
        if IsHeapObject(api_symbol_table.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, api_symbol_table)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(api_symbol_table))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        api_symbol_table.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*api_symbol_table))");
        }
        let api_private_symbol_table =
            Handle::<Object>::new_T_172::<RegisteredSymbolTable>(Factory::api_private_symbol_table(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<RegisteredSymbolTable>(
            api_private_symbol_table.internal_op_deref_const_2e33d(),
            Heap::api_private_symbol_table(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*api_private_symbol_table == heap->api_private_symbol_table()");
        if IsHeapObject(api_private_symbol_table.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, api_private_symbol_table)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(api_private_symbol_table))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        api_private_symbol_table.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*api_private_symbol_table))");
        }
        let script_list = Handle::<Object>::new_T_172::<WeakArrayList>(Factory::script_list(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<WeakArrayList>(
            script_list.internal_op_deref_const_2e33d(),
            Heap::script_list(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*script_list == heap->script_list()");
        if IsHeapObject(script_list.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, script_list)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(script_list))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        script_list.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*script_list))");
        }
        let materialized_objects = Handle::<Object>::new_T_172::<FixedArray>(Factory::materialized_objects(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<FixedArray>(
            materialized_objects.internal_op_deref_const_2e33d(),
            Heap::materialized_objects(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*materialized_objects == heap->materialized_objects()");
        if IsHeapObject(materialized_objects.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, materialized_objects)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(materialized_objects))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        materialized_objects.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*materialized_objects))");
        }
        let detached_contexts = Handle::<Object>::new_T_172::<WeakArrayList>(Factory::detached_contexts(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<WeakArrayList>(
            detached_contexts.internal_op_deref_const_2e33d(),
            Heap::detached_contexts(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*detached_contexts == heap->detached_contexts()");
        if IsHeapObject(detached_contexts.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, detached_contexts)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(detached_contexts))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        detached_contexts.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*detached_contexts))");
        }
        let feedback_vectors_for_profiling_tools = Factory::feedback_vectors_for_profiling_tools(factory);
        let _cmp = CmpEQImpl_5af9(
            feedback_vectors_for_profiling_tools.internal_op_deref_const_2e33d(),
            Heap::feedback_vectors_for_profiling_tools(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*feedback_vectors_for_profiling_tools == heap->feedback_vectors_for_profiling_tools()"
        );
        if IsHeapObject(feedback_vectors_for_profiling_tools.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, feedback_vectors_for_profiling_tools)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                feedback_vectors_for_profiling_tools,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        feedback_vectors_for_profiling_tools.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*feedback_vectors_for_profiling_tools))"
            );
        }
        let serialized_objects = Handle::<Object>::new_T_172::<HeapObject>(Factory::serialized_objects(factory));
        let _cmp = CmpEQImpl_d221(serialized_objects.internal_op_deref_const_2e33d(), Heap::serialized_objects(heap));
        rt::check!(_cmp, V8_Fatal, c"*serialized_objects == heap->serialized_objects()");
        if IsHeapObject(serialized_objects.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, serialized_objects)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(serialized_objects))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        serialized_objects.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*serialized_objects))");
        }
        let serialized_global_proxy_sizes =
            Handle::<Object>::new_T_172::<FixedArray>(Factory::serialized_global_proxy_sizes(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<FixedArray>(
            serialized_global_proxy_sizes.internal_op_deref_const_2e33d(),
            Heap::serialized_global_proxy_sizes(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*serialized_global_proxy_sizes == heap->serialized_global_proxy_sizes()");
        if IsHeapObject(serialized_global_proxy_sizes.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, serialized_global_proxy_sizes)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(serialized_global_proxy_sizes))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        serialized_global_proxy_sizes.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*serialized_global_proxy_sizes))"
            );
        }
        let message_listeners = Handle::<Object>::new_T_172::<ArrayList>(Factory::message_listeners(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<ArrayList>(
            message_listeners.internal_op_deref_const_2e33d(),
            Heap::message_listeners(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*message_listeners == heap->message_listeners()");
        if IsHeapObject(message_listeners.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, message_listeners)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(message_listeners))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        message_listeners.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*message_listeners))");
        }
        let current_microtask = Handle::<Object>::new_T_172::<HeapObject>(Factory::current_microtask(factory));
        let _cmp = CmpEQImpl_d221(current_microtask.internal_op_deref_const_2e33d(), Heap::current_microtask(heap));
        rt::check!(_cmp, V8_Fatal, c"*current_microtask == heap->current_microtask()");
        if IsHeapObject(current_microtask.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, current_microtask)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(current_microtask))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        current_microtask.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*current_microtask))");
        }
        let weak_refs_keep_during_job =
            Handle::<Object>::new_T_172::<HeapObject>(Factory::weak_refs_keep_during_job(factory));
        let _cmp = CmpEQImpl_d221(
            weak_refs_keep_during_job.internal_op_deref_const_2e33d(),
            Heap::weak_refs_keep_during_job(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*weak_refs_keep_during_job == heap->weak_refs_keep_during_job()");
        if IsHeapObject(weak_refs_keep_during_job.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, weak_refs_keep_during_job)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(weak_refs_keep_during_job))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        weak_refs_keep_during_job.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*weak_refs_keep_during_job))");
        }
        let functions_marked_for_manual_optimization = Factory::functions_marked_for_manual_optimization(factory);
        let _cmp = CmpEQImpl_5af9(
            functions_marked_for_manual_optimization.internal_op_deref_const_2e33d(),
            Heap::functions_marked_for_manual_optimization(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*functions_marked_for_manual_optimization == heap->functions_marked_for_manual_optimization()"
        );
        if IsHeapObject(functions_marked_for_manual_optimization.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, functions_marked_for_manual_optimization)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                functions_marked_for_manual_optimization,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        functions_marked_for_manual_optimization.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*functions_marked_for_manual_optimization))"
            );
        }
        let functions_marked_for_disabled_eager_inlining =
            Factory::functions_marked_for_disabled_eager_inlining(factory);
        let _cmp = CmpEQImpl_5af9(
            functions_marked_for_disabled_eager_inlining.internal_op_deref_const_2e33d(),
            Heap::functions_marked_for_disabled_eager_inlining(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*functions_marked_for_disabled_eager_inlining == heap->functions_marked_for_disabled_eager_inlining()"
        );
        if IsHeapObject(functions_marked_for_disabled_eager_inlining.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, functions_marked_for_disabled_eager_inlining)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                functions_marked_for_disabled_eager_inlining,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        functions_marked_for_disabled_eager_inlining.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*functions_marked_for_disabled_eager_inlining))"
            );
        }
        let basic_block_profiling_data =
            Handle::<Object>::new_T_172::<ArrayList>(Factory::basic_block_profiling_data(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<ArrayList>(
            basic_block_profiling_data.internal_op_deref_const_2e33d(),
            Heap::basic_block_profiling_data(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*basic_block_profiling_data == heap->basic_block_profiling_data()");
        if IsHeapObject(basic_block_profiling_data.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, basic_block_profiling_data)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(basic_block_profiling_data))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        basic_block_profiling_data.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*basic_block_profiling_data))"
            );
        }
        let shared_wasm_memories = Handle::<Object>::new_T_172::<WeakArrayList>(Factory::shared_wasm_memories(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<WeakArrayList>(
            shared_wasm_memories.internal_op_deref_const_2e33d(),
            Heap::shared_wasm_memories(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*shared_wasm_memories == heap->shared_wasm_memories()");
        if IsHeapObject(shared_wasm_memories.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, shared_wasm_memories)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(shared_wasm_memories))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        shared_wasm_memories.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*shared_wasm_memories))");
        }
        let locals_block_list_cache =
            Handle::<Object>::new_T_172::<HeapObject>(Factory::locals_block_list_cache(factory));
        let _cmp = CmpEQImpl_d221(
            locals_block_list_cache.internal_op_deref_const_2e33d(),
            Heap::locals_block_list_cache(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*locals_block_list_cache == heap->locals_block_list_cache()");
        if IsHeapObject(locals_block_list_cache.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, locals_block_list_cache)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(locals_block_list_cache))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        locals_block_list_cache.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*locals_block_list_cache))");
        }
        let js_to_wasm_wrappers =
            Handle::<Object>::new_T_172::<ProtectedWeakFixedArray>(Factory::js_to_wasm_wrappers(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<ProtectedWeakFixedArray>(
            js_to_wasm_wrappers.internal_op_deref_const_2e33d(),
            Heap::js_to_wasm_wrappers(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*js_to_wasm_wrappers == heap->js_to_wasm_wrappers()");
        if IsHeapObject(js_to_wasm_wrappers.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, js_to_wasm_wrappers)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(js_to_wasm_wrappers))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        js_to_wasm_wrappers.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*js_to_wasm_wrappers))");
        }
        let wasm_canonical_rtts = Handle::<Object>::new_T_172::<WeakFixedArray>(Factory::wasm_canonical_rtts(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<WeakFixedArray>(
            wasm_canonical_rtts.internal_op_deref_const_2e33d(),
            Heap::wasm_canonical_rtts(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*wasm_canonical_rtts == heap->wasm_canonical_rtts()");
        if IsHeapObject(wasm_canonical_rtts.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, wasm_canonical_rtts)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(wasm_canonical_rtts))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        wasm_canonical_rtts.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*wasm_canonical_rtts))");
        }
        let wasm_shared_canonical_rtts =
            Handle::<Object>::new_T_172::<WeakFixedArray>(Factory::wasm_shared_canonical_rtts(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<WeakFixedArray>(
            wasm_shared_canonical_rtts.internal_op_deref_const_2e33d(),
            Heap::wasm_shared_canonical_rtts(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*wasm_shared_canonical_rtts == heap->wasm_shared_canonical_rtts()");
        if IsHeapObject(wasm_shared_canonical_rtts.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, wasm_shared_canonical_rtts)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(wasm_shared_canonical_rtts))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        wasm_shared_canonical_rtts.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*wasm_shared_canonical_rtts))"
            );
        }
        let error_stack_getter_fun_template =
            Handle::<Object>::new_T_172::<FunctionTemplateInfo>(Factory::error_stack_getter_fun_template(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<FunctionTemplateInfo>(
            error_stack_getter_fun_template.internal_op_deref_const_2e33d(),
            Heap::error_stack_getter_fun_template(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*error_stack_getter_fun_template == heap->error_stack_getter_fun_template()");
        if IsHeapObject(error_stack_getter_fun_template.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, error_stack_getter_fun_template)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(error_stack_getter_fun_template))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        error_stack_getter_fun_template.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*error_stack_getter_fun_template))"
            );
        }
        let error_stack_setter_fun_template =
            Handle::<Object>::new_T_172::<FunctionTemplateInfo>(Factory::error_stack_setter_fun_template(factory));
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<FunctionTemplateInfo>(
            error_stack_setter_fun_template.internal_op_deref_const_2e33d(),
            Heap::error_stack_setter_fun_template(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*error_stack_setter_fun_template == heap->error_stack_setter_fun_template()");
        if IsHeapObject(error_stack_setter_fun_template.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, error_stack_setter_fun_template)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(error_stack_setter_fun_template))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        error_stack_setter_fun_template.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*error_stack_setter_fun_template))"
            );
        }
        let last_script_id = Handle::<Object>::new_T_172::<Smi>(Factory::last_script_id(factory));
        let _cmp = CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref(
            last_script_id.internal_op_deref_const_2e33d(),
            Heap::last_script_id(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*last_script_id == heap->last_script_id()");
        if IsHeapObject(last_script_id.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, last_script_id)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(last_script_id))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        last_script_id.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*last_script_id))");
        }
        let last_debugging_id = Handle::<Object>::new_T_172::<Smi>(Factory::last_debugging_id(factory));
        let _cmp = CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref(
            last_debugging_id.internal_op_deref_const_2e33d(),
            Heap::last_debugging_id(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*last_debugging_id == heap->last_debugging_id()");
        if IsHeapObject(last_debugging_id.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, last_debugging_id)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(last_debugging_id))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        last_debugging_id.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*last_debugging_id))");
        }
        let last_stack_trace_id = Handle::<Object>::new_T_172::<Smi>(Factory::last_stack_trace_id(factory));
        let _cmp = CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref(
            last_stack_trace_id.internal_op_deref_const_2e33d(),
            Heap::last_stack_trace_id(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*last_stack_trace_id == heap->last_stack_trace_id()");
        if IsHeapObject(last_stack_trace_id.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, last_stack_trace_id)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(last_stack_trace_id))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        last_stack_trace_id.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*last_stack_trace_id))");
        }
        let next_template_serial_number =
            Handle::<Object>::new_T_172::<Smi>(Factory::next_template_serial_number(factory));
        let _cmp = CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref(
            next_template_serial_number.internal_op_deref_const_2e33d(),
            Heap::next_template_serial_number(heap),
        );
        rt::check!(_cmp, V8_Fatal, c"*next_template_serial_number == heap->next_template_serial_number()");
        if IsHeapObject(next_template_serial_number.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, next_template_serial_number)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(next_template_serial_number))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        next_template_serial_number.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*next_template_serial_number))"
            );
        }
        let construct_stub_create_deopt_pc_offset =
            Handle::<Object>::new_T_172::<Smi>(Factory::construct_stub_create_deopt_pc_offset(factory));
        let _cmp = CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref(
            construct_stub_create_deopt_pc_offset.internal_op_deref_const_2e33d(),
            Heap::construct_stub_create_deopt_pc_offset(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*construct_stub_create_deopt_pc_offset == heap->construct_stub_create_deopt_pc_offset()"
        );
        if IsHeapObject(construct_stub_create_deopt_pc_offset.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, construct_stub_create_deopt_pc_offset)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                construct_stub_create_deopt_pc_offset,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        construct_stub_create_deopt_pc_offset.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*construct_stub_create_deopt_pc_offset))"
            );
        }
        let construct_stub_invoke_deopt_pc_offset =
            Handle::<Object>::new_T_172::<Smi>(Factory::construct_stub_invoke_deopt_pc_offset(factory));
        let _cmp = CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref(
            construct_stub_invoke_deopt_pc_offset.internal_op_deref_const_2e33d(),
            Heap::construct_stub_invoke_deopt_pc_offset(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*construct_stub_invoke_deopt_pc_offset == heap->construct_stub_invoke_deopt_pc_offset()"
        );
        if IsHeapObject(construct_stub_invoke_deopt_pc_offset.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, construct_stub_invoke_deopt_pc_offset)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                construct_stub_invoke_deopt_pc_offset,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        construct_stub_invoke_deopt_pc_offset.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*construct_stub_invoke_deopt_pc_offset))"
            );
        }
        let deopt_pc_offset_after_adapt_shadow_stack =
            Handle::<Object>::new_T_172::<Smi>(Factory::deopt_pc_offset_after_adapt_shadow_stack(factory));
        let _cmp = CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref(
            deopt_pc_offset_after_adapt_shadow_stack.internal_op_deref_const_2e33d(),
            Heap::deopt_pc_offset_after_adapt_shadow_stack(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*deopt_pc_offset_after_adapt_shadow_stack == heap->deopt_pc_offset_after_adapt_shadow_stack()"
        );
        if IsHeapObject(deopt_pc_offset_after_adapt_shadow_stack.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, deopt_pc_offset_after_adapt_shadow_stack)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                deopt_pc_offset_after_adapt_shadow_stack,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        deopt_pc_offset_after_adapt_shadow_stack.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*deopt_pc_offset_after_adapt_shadow_stack))"
            );
        }
        let interpreter_entry_return_pc_offset =
            Handle::<Object>::new_T_172::<Smi>(Factory::interpreter_entry_return_pc_offset(factory));
        let _cmp = CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref(
            interpreter_entry_return_pc_offset.internal_op_deref_const_2e33d(),
            Heap::interpreter_entry_return_pc_offset(heap),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"*interpreter_entry_return_pc_offset == heap->interpreter_entry_return_pc_offset()"
        );
        if IsHeapObject(interpreter_entry_return_pc_offset.internal_op_deref_const_2e33d())
            && !CanBeInReadOnlySpace(factory, interpreter_entry_return_pc_offset)
            && !IsUninitializedHole(DirectHandle::<Object>::internal_new_T_674_f08ef(
                interpreter_entry_return_pc_offset,
            ))
        {
            let _cmp = base_CmpNEImpl_T_T_425_954ef(
                RO_SPACE,
                GetSpaceFromObject(Tagged_Object::new_TaggedImpl_1_usize(
                    Cast_HeapObject_Object_Tagged(
                        interpreter_entry_return_pc_offset.internal_op_deref_const_2e33d(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .base,
                )),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"RO_SPACE != GetSpaceFromObject(Cast<HeapObject>(*interpreter_entry_return_pc_offset))"
            );
        }
    }
}

pub static RootsTest_TestHeapRootsNotReadOnly_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RootsTest_TestHeapRootsNotReadOnly_Test_test_info_() {
    *RootsTest_TestHeapRootsNotReadOnly_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_4119);
            string::ctor_0(t_1.p(), c"RootsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TestHeapRootsNotReadOnly".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/roots-unittest.cc".as_ptr(),
                    105,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/roots-unittest.cc".as_ptr(),
                    105,
                ),
                unique_ptr_4119::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RootsTest_TestHeapRootsNotReadOnly_Test>>(
                        TestFactoryImpl::<RootsTest_TestHeapRootsNotReadOnly_Test>::internal_new_6d122(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RootsTest_TestHeapRootsNotReadOnly_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsTest_TestHeapNumberList_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootsTest_TestHeapNumberList_Test_vtable {
    pub destroy: unsafe fn(*mut RootsTest_TestHeapNumberList_Test),
    pub delete: unsafe fn(*mut RootsTest_TestHeapNumberList_Test),
    pub SetUp: unsafe fn(*mut RootsTest_TestHeapNumberList_Test),
    pub TearDown: unsafe fn(*mut RootsTest_TestHeapNumberList_Test),
    pub TestBody: unsafe fn(*mut RootsTest_TestHeapNumberList_Test),
    pub Setup: unsafe fn(*mut RootsTest_TestHeapNumberList_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RootsTest_TestHeapNumberList_Test_VTABLE: rt::Const<
    (rt::VTable<RootsTest_TestHeapNumberList_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RootsTest_TestHeapNumberList_Test_vtable {
        destroy: RootsTest_TestHeapNumberList_Test::dtor,
        delete: |p0| unsafe {
            RootsTest_TestHeapNumberList_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RootsTest_TestHeapNumberList_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RootsTest_TestHeapNumberList_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const RootsTest_TestHeapNumberList_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let roots = ReadOnlyRoots::new_Isolate_ptr(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
            this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        ));
        let mut pos = root_index::kFirstReadOnlyRoot;
        while pos <= root_index::kLastReadOnlyRoot {
            'next: {
                if pos == root_index::kWasmNull {
                    break 'next;
                }
                let obj = roots.object_at(pos);
                let in_nr_range = pos >= root_index::kFirstHeapNumberRoot && pos <= root_index::kLastHeapNumberRoot;
                let _cmp = CmpEQImpl_bool_bool(IsHeapNumber(obj), in_nr_range);
                rt::check!(_cmp, V8_Fatal, c"IsHeapNumber(obj) == in_nr_range");
            }
            op_inc(&raw mut pos);
        }
    }
}

pub static RootsTest_TestHeapNumberList_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RootsTest_TestHeapNumberList_Test_test_info_() {
    *RootsTest_TestHeapNumberList_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_181a);
        string::ctor_0(t_1.p(), c"RootsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestHeapNumberList".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/roots-unittest.cc".as_ptr(),
                112,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/roots-unittest.cc".as_ptr(),
                112,
            ),
            unique_ptr_181a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RootsTest_TestHeapNumberList_Test>>(TestFactoryImpl::<
                    RootsTest_TestHeapNumberList_Test,
                >::internal_new_a6c38(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RootsTest_TestHeapNumberList_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
