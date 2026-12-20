// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-name-dictionary-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_usize_usize, CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::common::globals::{AllocationHint, allocation_type, kTaggedSize};
use crate::src::copies::base::logging::CmpEQImpl_u32_u32;
use crate::src::copies::lib::__optional::optional::optional_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_Name, DirectHandle_Object, DirectHandle_SwissNameDictionary,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::swiss_name_dictionary::{
    SwissNameDictionary, SwissNameDictionary_IndexIterable, SwissNameDictionary_IndexIterator,
};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_0143_712_30143, __Cr_make_unique_80d3_712_380d3, __Cr_make_unique_85da_712_285da,
    __Cr_unique_ptr_0ab0_80ab0, __Cr_unique_ptr_57a2_f57a2, __Cr_unique_ptr_7b31_67b31, __Cr_unique_ptr_84c8_384c8,
    __Cr_unique_ptr_8508_18508, make_unique_0399, make_unique_0afd, make_unique_0dc7, make_unique_18e2,
    make_unique_1b58, make_unique_304a, make_unique_3446, make_unique_3f38, make_unique_49aa, make_unique_5079,
    make_unique_5cc5, make_unique_5d8c, make_unique_7918, make_unique_7ddb, make_unique_9eae, make_unique_be90,
    make_unique_d4e0, make_unique_da4c, make_unique_dfd7, make_unique_ebca, make_unique_fd99, make_unique_ff23,
    unique_ptr_1653, unique_ptr_2452, unique_ptr_2638, unique_ptr_2bc4, unique_ptr_33dd, unique_ptr_3ff2,
    unique_ptr_4b98, unique_ptr_55e8, unique_ptr_6d0c, unique_ptr_7a22, unique_ptr_8b45, unique_ptr_9c4c,
    unique_ptr_9cea, unique_ptr_9dcc, unique_ptr_ac77, unique_ptr_b12f, unique_ptr_c67a, unique_ptr_f0eb,
    unique_ptr_f615, unique_ptr_fd10,
};
use crate::test_::unittests::copies::lib::__optional::optional::{FakeH1Opt, FakeH2Opt};
use crate::test_::unittests::copies::lib::unordered_map::KeyCache;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_9fd7;
use crate::test_::unittests::copies::src::handles::handles::direct_handle_ReadOnly_FixedArray;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    internal_GetTypeId_TestWithIsolate_417_06a64, internal_SuiteApiResolver_TestWithIsolate_ac8b2,
};
use crate::test_::unittests::objects::swiss_name_dictionary_infra::{CreateKeyWithHash, Key};
use crate::test_::unittests::objects::swiss_name_dictionary_shared_tests::SharedSwissTableTests_RuntimeTestRunner;
use crate::test_::unittests::test_utils::{internal_TestWithIsolate, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

// Executes tests by executing C++ versions of dictionary operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeTestRunner {
    pub table: DirectHandle_SwissNameDictionary,
    pub isolate_: *mut Isolate,
    pub keys_: *mut KeyCache,
}

impl RuntimeTestRunner {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, initial_capacity: u32, keys: *mut KeyCache) -> Self {
        let mut this = Self { table: DirectHandle_SwissNameDictionary::new(), isolate_: isolate, keys_: keys };
        this.table = DirectHandle_SwissNameDictionary::new_SwissNameDictionary(
            FactoryBase_Factory::NewSwissNameDictionaryWithCapacity(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                initial_capacity,
                allocation_type::kYoung,
            ),
        );
        this
    }

    // The runtime implementations does not depend on the CPU features and
    // therefore always work.
    #[inline]
    pub unsafe fn IsEnabled() -> bool { true }

    pub unsafe fn Add(this: *mut Self, key: DirectHandle_Name, value: DirectHandle_Object, details: PropertyDetails) {
        let updated_table = SwissNameDictionary::Add_Isolate_DirectHandle(
            (*this).isolate_,
            (*this).table,
            key,
            value,
            details,
            std::ptr::null_mut::<InternalIndex>(),
        );
        (*this).table = updated_table;
    }

    pub unsafe fn FindEntry(this: *mut Self, key: DirectHandle_Name) -> InternalIndex {
        SwissNameDictionary::FindEntry_Isolate_DirectHandle_Object(
            (*this).table.op_arrow().op_arrow().op_arrow(),
            (*this).isolate_,
            DirectHandle_Object::new_Name_DirectHandle_Name(key),
        )
    }

    pub unsafe fn GetData(this: *mut Self, entry: InternalIndex) -> DirectHandle_FixedArray {
        if entry.is_found() {
            let data = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                3,
                allocation_type::kYoung,
                AllocationHint::new(),
            ));
            TaggedArrayBase_FixedArray_Object::set(
                data.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                0,
                SwissNameDictionary::KeyAt_InternalIndex((*this).table.op_arrow().op_arrow().op_arrow(), entry),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            TaggedArrayBase_FixedArray_Object::set(
                data.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                1,
                SwissNameDictionary::ValueAt((*this).table.op_arrow().op_arrow().op_arrow(), entry),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                data.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                2,
                SwissNameDictionary::DetailsAt_InternalIndex((*this).table.op_arrow().op_arrow().op_arrow(), entry)
                    .AsSmi(),
            );
            data
        } else {
            DirectHandle_FixedArray::new_ReadOnly_FixedArray(direct_handle_ReadOnly_FixedArray(
                ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).empty_fixed_array(),
                (*this).isolate_,
            ))
        }
    }

    pub unsafe fn Put(
        this: *mut Self,
        entry: InternalIndex,
        new_value: DirectHandle_Object,
        new_details: PropertyDetails,
    ) {
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        SwissNameDictionary::ValueAtPut_InternalIndex(
            (*this).table.op_arrow().op_arrow().op_arrow(),
            entry,
            new_value.op_deref(),
        );
        SwissNameDictionary::DetailsAtPut_InternalIndex(
            (*this).table.op_arrow().op_arrow().op_arrow(),
            entry,
            new_details,
        );
    }

    pub unsafe fn Delete(this: *mut Self, entry: InternalIndex) {
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        (*this).table = SwissNameDictionary::DeleteEntry_DirectHandle((*this).isolate_, (*this).table, entry);
    }

    pub unsafe fn CheckCounts(
        this: *mut Self,
        mut capacity: optional_u32,
        mut elements: optional_u32,
        mut deleted: optional_u32,
    ) {
        if capacity.base.base.base.base.base.has_value() {
            let _cmp = CmpEQImpl_u32_u32(
                *optional_u32::value(&raw mut capacity),
                SwissNameDictionary::Capacity((*this).table.op_arrow().op_arrow().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"capacity.value() == table->Capacity()");
        }
        if elements.base.base.base.base.base.has_value() {
            let _cmp = CmpEQImpl_u32_u32(
                *optional_u32::value(&raw mut elements),
                SwissNameDictionary::NumberOfElements((*this).table.op_arrow().op_arrow().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"elements.value() == table->NumberOfElements()");
        }
        if deleted.base.base.base.base.base.has_value() {
            let _cmp = CmpEQImpl_u32_u32(
                *optional_u32::value(&raw mut deleted),
                SwissNameDictionary::NumberOfDeletedElements((*this).table.op_arrow().op_arrow().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"deleted.value() == table->NumberOfDeletedElements()");
        }
    }

    pub unsafe fn CheckEnumerationOrder(this: *mut Self, expected_keys: *const vector_string) {
        let roots = ReadOnlyRoots::new_Isolate_ptr((*this).isolate_);
        let mut i: usize = 0;
        let mut range_1 = SwissNameDictionary::IterateEntriesOrdered((*this).table.op_arrow().op_arrow().op_arrow());
        let mut begin_1 = SwissNameDictionary_IndexIterable::begin(&raw mut range_1);
        let end_1 = SwissNameDictionary_IndexIterable::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let index = SwissNameDictionary_IndexIterator::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            if SwissNameDictionary::ToKey_InternalIndex(
                (*this).table.op_arrow().op_arrow().op_arrow(),
                roots,
                index,
                &raw mut key,
            ) {
                let _cmp = CmpLTImpl_usize_usize(i, vector_string::__Cr_size_const_b1cb9(expected_keys));
                rt::check!(_cmp, V8_Fatal, c"i < expected_keys.size()");
                let expected_key: DirectHandle_Name = {
                    rt::temp!(t_1, Key);
                    CreateKeyWithHash((*this).isolate_, (*this).keys_, {
                        let v_2 = t_1.p();
                        string::__Cr_ctor_string_ref_366d5(
                            &raw mut (*v_2).str_,
                            vector_string::__Cr_op_index_usize_const_b1690(expected_keys, i),
                        );
                        (*v_2).h1_override = FakeH1Opt::new();
                        (*v_2).h2_override = FakeH2Opt::new();
                        t_1.live()
                    })
                };
                let _cmp = CmpEQImpl_9fd7(key, expected_key.op_deref());
                rt::check!(_cmp, V8_Fatal, c"key == *expected_key");
                i = i.wrapping_add(1);
            }
            SwissNameDictionary_IndexIterator::op_inc(&raw mut begin_1);
        }
        let _cmp = CmpEQImpl_usize_usize(i, vector_string::__Cr_size_const_b1cb9(expected_keys));
        rt::check!(_cmp, V8_Fatal, c"i == expected_keys.size()");
    }

    pub unsafe fn RehashInplace(this: *mut Self) {
        SwissNameDictionary::Rehash_Isolate((*this).table.op_arrow().op_arrow().op_arrow(), (*this).isolate_);
    }

    pub unsafe fn Shrink(this: *mut Self) {
        (*this).table = SwissNameDictionary::Shrink_DirectHandle((*this).isolate_, (*this).table);
    }

    pub unsafe fn CheckCopy(this: *mut Self) {
        let copy = SwissNameDictionary::ShallowCopy((*this).isolate_, (*this).table);
        rt::check!(
            SwissNameDictionary::EqualsForTesting((*this).table.op_arrow().op_arrow().op_arrow(), copy.op_deref()),
            V8_Fatal,
            c"table->EqualsForTesting(*copy)"
        );
    }

    pub unsafe fn VerifyHeap(this: *mut Self) {}

    pub unsafe fn PrintTable(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_CapacityFor_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_CapacityFor_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_CapacityFor_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_CapacityFor_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_CapacityFor_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_CapacityFor_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_CapacityFor_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_CapacityFor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_CapacityFor_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_CapacityFor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_CapacityFor_Test_vtable {
        destroy: SwissNameDictionaryTest_CapacityFor_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_CapacityFor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_CapacityFor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_CapacityFor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_CapacityFor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut elements: u32 = 0;
        while elements <= 32 {
            let capacity = SwissNameDictionary::CapacityFor(elements);
            if elements == 0 {
                let _cmp = CmpEQImpl_u32_u32(0, capacity);
                rt::check!(_cmp, V8_Fatal, c"0u == capacity");
            } else if elements <= 3 {
                let _cmp = CmpEQImpl_u32_u32(4, capacity);
                rt::check!(_cmp, V8_Fatal, c"4u == capacity");
            } else if elements == 4 {
                rt::check!(
                    SwissNameDictionary::kGroupWidth != 8 || capacity == 8,
                    V8_Fatal,
                    c"SwissNameDictionary::kGroupWidth == 8 implies capacity == 8"
                );
                rt::check!(
                    SwissNameDictionary::kGroupWidth != 16 || capacity == 4,
                    V8_Fatal,
                    c"SwissNameDictionary::kGroupWidth == 16 implies capacity == 4"
                );
            } else if elements <= 7 {
                let _cmp = CmpEQImpl_u32_u32(8, capacity);
                rt::check!(_cmp, V8_Fatal, c"8u == capacity");
            } else if elements <= 14 {
                let _cmp = CmpEQImpl_u32_u32(16, capacity);
                rt::check!(_cmp, V8_Fatal, c"16u == capacity");
            } else if elements <= 28 {
                let _cmp = CmpEQImpl_u32_u32(32, capacity);
                rt::check!(_cmp, V8_Fatal, c"32u == capacity");
            } else if elements <= 32 {
                let _cmp = CmpEQImpl_u32_u32(64, capacity);
                rt::check!(_cmp, V8_Fatal, c"64u == capacity");
            }
            elements = elements.wrapping_add(1);
        }
    }
}

pub static SwissNameDictionaryTest_CapacityFor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_CapacityFor_Test_test_info_() {
    *SwissNameDictionaryTest_CapacityFor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7a22);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CapacityFor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                163,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                163,
            ),
            unique_ptr_7a22::release({
                *t_4.p() = make_unique_5cc5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_CapacityFor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_MaxUsableCapacity_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_MaxUsableCapacity_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_MaxUsableCapacity_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_MaxUsableCapacity_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_MaxUsableCapacity_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_MaxUsableCapacity_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_MaxUsableCapacity_Test),
    pub Setup:
        unsafe fn(*mut SwissNameDictionaryTest_MaxUsableCapacity_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_MaxUsableCapacity_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_MaxUsableCapacity_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_MaxUsableCapacity_Test_vtable {
        destroy: SwissNameDictionaryTest_MaxUsableCapacity_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_MaxUsableCapacity_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_MaxUsableCapacity_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_MaxUsableCapacity_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_MaxUsableCapacity_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = CmpEQImpl_u32_u32(0, SwissNameDictionary::MaxUsableCapacity(0));
        rt::check!(_cmp, V8_Fatal, c"0u == SwissNameDictionary::MaxUsableCapacity(0)");
        rt::check!(
            SwissNameDictionary::kGroupWidth != 8 || SwissNameDictionary::MaxUsableCapacity(4) == 3,
            V8_Fatal,
            c"SwissNameDictionary::kGroupWidth == 8 implies SwissNameDictionary::MaxUsableCapacity(4) == 3"
        );
        rt::check!(
            SwissNameDictionary::kGroupWidth != 16 || SwissNameDictionary::MaxUsableCapacity(4) == 4,
            V8_Fatal,
            c"SwissNameDictionary::kGroupWidth == 16 implies SwissNameDictionary::MaxUsableCapacity(4) == 4"
        );
        let _cmp = CmpEQImpl_u32_u32(7, SwissNameDictionary::MaxUsableCapacity(8));
        rt::check!(_cmp, V8_Fatal, c"7u == SwissNameDictionary::MaxUsableCapacity(8)");
        let _cmp = CmpEQImpl_u32_u32(14, SwissNameDictionary::MaxUsableCapacity(16));
        rt::check!(_cmp, V8_Fatal, c"14u == SwissNameDictionary::MaxUsableCapacity(16)");
        let _cmp = CmpEQImpl_u32_u32(28, SwissNameDictionary::MaxUsableCapacity(32));
        rt::check!(_cmp, V8_Fatal, c"28u == SwissNameDictionary::MaxUsableCapacity(32)");
    }
}

pub static SwissNameDictionaryTest_MaxUsableCapacity_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_MaxUsableCapacity_Test_test_info_() {
    *SwissNameDictionaryTest_MaxUsableCapacity_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9dcc);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MaxUsableCapacity".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    185,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                185,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                185,
            ),
            unique_ptr_9dcc::release({
                *t_4.p() = make_unique_dfd7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_MaxUsableCapacity_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_SizeFor_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_SizeFor_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_SizeFor_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_SizeFor_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_SizeFor_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_SizeFor_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_SizeFor_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_SizeFor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_SizeFor_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_SizeFor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_SizeFor_Test_vtable {
        destroy: SwissNameDictionaryTest_SizeFor_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_SizeFor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_SizeFor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_SizeFor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_SizeFor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let baseline = (size_of::<HeapObject>() + 4 + 4 + kTaggedSize as usize) as u32;
        let size_0: u32 = baseline.wrapping_add(SwissNameDictionary::kGroupWidth);
        let size_4: u32 = baseline
            .wrapping_add((4 * 2 * kTaggedSize) as u32)
            .wrapping_add(4)
            .wrapping_add(SwissNameDictionary::kGroupWidth)
            .wrapping_add(4);
        let size_8: u32 = baseline
            .wrapping_add((8 * 2 * kTaggedSize) as u32)
            .wrapping_add(8)
            .wrapping_add(SwissNameDictionary::kGroupWidth)
            .wrapping_add(8);
        let _cmp = CmpEQImpl_u32_u32(SwissNameDictionary::SizeFor(0), size_0);
        rt::check!(_cmp, V8_Fatal, c"SwissNameDictionary::SizeFor(0) == size_0");
        let _cmp = CmpEQImpl_u32_u32(SwissNameDictionary::SizeFor(4), size_4);
        rt::check!(_cmp, V8_Fatal, c"SwissNameDictionary::SizeFor(4) == size_4");
        let _cmp = CmpEQImpl_u32_u32(SwissNameDictionary::SizeFor(8), size_8);
        rt::check!(_cmp, V8_Fatal, c"SwissNameDictionary::SizeFor(8) == size_8");
    }
}

pub static SwissNameDictionaryTest_SizeFor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_SizeFor_Test_test_info_() {
    *SwissNameDictionaryTest_SizeFor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9c4c);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SizeFor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    196,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                196,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                196,
            ),
            unique_ptr_9c4c::release({
                *t_4.p() = make_unique_0dc7();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_SizeFor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_AddAtBoundaries_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_AddAtBoundaries_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_AddAtBoundaries_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_AddAtBoundaries_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_AddAtBoundaries_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_AddAtBoundaries_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_AddAtBoundaries_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_AddAtBoundaries_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_AddAtBoundaries_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_AddAtBoundaries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_AddAtBoundaries_Test_vtable {
        destroy: SwissNameDictionaryTest_AddAtBoundaries_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_AddAtBoundaries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_AddAtBoundaries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_AddAtBoundaries_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_AddAtBoundaries_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestAddAtBoundaries(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_AddAtBoundaries_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_AddAtBoundaries_Test_test_info_() {
    *SwissNameDictionaryTest_AddAtBoundaries_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2452);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_2452::release({
                *t_4.p() = make_unique_9eae();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_AddAtBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_Allocation_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_Allocation_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_Allocation_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_Allocation_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_Allocation_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_Allocation_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_Allocation_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_Allocation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_Allocation_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_Allocation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_Allocation_Test_vtable {
        destroy: SwissNameDictionaryTest_Allocation_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_Allocation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_Allocation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_Allocation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_Allocation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestAllocation(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_Allocation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_Allocation_Test_test_info_() {
    *SwissNameDictionaryTest_Allocation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_33dd);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Allocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_33dd::release({
                *t_4.p() = __Cr_make_unique_0143_712_30143();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_Allocation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_AtFullCapacity_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_AtFullCapacity_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_AtFullCapacity_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_AtFullCapacity_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_AtFullCapacity_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_AtFullCapacity_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_AtFullCapacity_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_AtFullCapacity_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_AtFullCapacity_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_AtFullCapacity_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_AtFullCapacity_Test_vtable {
        destroy: SwissNameDictionaryTest_AtFullCapacity_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_AtFullCapacity_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_AtFullCapacity_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_AtFullCapacity_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_AtFullCapacity_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestAtFullCapacity(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_AtFullCapacity_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_AtFullCapacity_Test_test_info_() {
    *SwissNameDictionaryTest_AtFullCapacity_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0ab0_80ab0);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AtFullCapacity".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            __Cr_unique_ptr_0ab0_80ab0::release({
                *t_4.p() = make_unique_da4c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_AtFullCapacity_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_BeyondInitialGroup_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_BeyondInitialGroup_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_BeyondInitialGroup_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_BeyondInitialGroup_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_BeyondInitialGroup_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_BeyondInitialGroup_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_BeyondInitialGroup_Test),
    pub Setup:
        unsafe fn(*mut SwissNameDictionaryTest_BeyondInitialGroup_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_BeyondInitialGroup_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_BeyondInitialGroup_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_BeyondInitialGroup_Test_vtable {
        destroy: SwissNameDictionaryTest_BeyondInitialGroup_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_BeyondInitialGroup_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_BeyondInitialGroup_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_BeyondInitialGroup_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_BeyondInitialGroup_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestBeyondInitialGroup(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_BeyondInitialGroup_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_BeyondInitialGroup_Test_test_info_() {
    *SwissNameDictionaryTest_BeyondInitialGroup_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fd10);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BeyondInitialGroup".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_fd10::release({
                *t_4.p() = make_unique_3446();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_BeyondInitialGroup_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_Copy_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_Copy_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_Copy_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_Copy_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_Copy_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_Copy_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_Copy_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_Copy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_Copy_Test_VTABLE: rt::Const<
    (rt::VTable<SwissNameDictionaryTest_Copy_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_Copy_Test_vtable {
        destroy: SwissNameDictionaryTest_Copy_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_Copy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_Copy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_Copy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_Copy_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestCopy(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_Copy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_Copy_Test_test_info_() {
    *SwissNameDictionaryTest_Copy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c67a);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Copy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_c67a::release({
                *t_4.p() = make_unique_0afd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_Copy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_DeleteAtBoundaries_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_DeleteAtBoundaries_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_DeleteAtBoundaries_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_DeleteAtBoundaries_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_DeleteAtBoundaries_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_DeleteAtBoundaries_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_DeleteAtBoundaries_Test),
    pub Setup:
        unsafe fn(*mut SwissNameDictionaryTest_DeleteAtBoundaries_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_DeleteAtBoundaries_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_DeleteAtBoundaries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_DeleteAtBoundaries_Test_vtable {
        destroy: SwissNameDictionaryTest_DeleteAtBoundaries_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_DeleteAtBoundaries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_DeleteAtBoundaries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_DeleteAtBoundaries_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_DeleteAtBoundaries_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestDeleteAtBoundaries(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_DeleteAtBoundaries_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_DeleteAtBoundaries_Test_test_info_() {
    *SwissNameDictionaryTest_DeleteAtBoundaries_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7b31_67b31);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeleteAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            __Cr_unique_ptr_7b31_67b31::release({
                *t_4.p() = make_unique_ebca();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_DeleteAtBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_Empty_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_Empty_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_Empty_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_Empty_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_Empty_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_Empty_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_Empty_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_Empty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_Empty_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_Empty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_Empty_Test_vtable {
        destroy: SwissNameDictionaryTest_Empty_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_Empty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_Empty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_Empty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestEmpty(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_Empty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_Empty_Test_test_info_() {
    *SwissNameDictionaryTest_Empty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f0eb);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_f0eb::release({
                *t_4.p() = __Cr_make_unique_80d3_712_380d3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_Empty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_EnumerationOrder_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_EnumerationOrder_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_EnumerationOrder_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_EnumerationOrder_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_EnumerationOrder_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_EnumerationOrder_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_EnumerationOrder_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_EnumerationOrder_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_EnumerationOrder_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_EnumerationOrder_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_EnumerationOrder_Test_vtable {
        destroy: SwissNameDictionaryTest_EnumerationOrder_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_EnumerationOrder_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_EnumerationOrder_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_EnumerationOrder_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_EnumerationOrder_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestEnumerationOrder(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_EnumerationOrder_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_EnumerationOrder_Test_test_info_() {
    *SwissNameDictionaryTest_EnumerationOrder_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b12f);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EnumerationOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_b12f::release({
                *t_4.p() = make_unique_0399();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_EnumerationOrder_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test),
    pub Setup: unsafe fn(
        *mut SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test_vtable {
        destroy: SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestOverwritePresentAtBoundaries(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test_test_info_() {
    *SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ac77);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OverwritePresentAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_ac77::release({
                *t_4.p() = make_unique_3f38();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_OverwritePresentAtBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_ReAddSameKey_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_ReAddSameKey_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_ReAddSameKey_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_ReAddSameKey_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_ReAddSameKey_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_ReAddSameKey_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_ReAddSameKey_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_ReAddSameKey_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_ReAddSameKey_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_ReAddSameKey_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_ReAddSameKey_Test_vtable {
        destroy: SwissNameDictionaryTest_ReAddSameKey_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_ReAddSameKey_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_ReAddSameKey_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_ReAddSameKey_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_ReAddSameKey_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestReAddSameKey(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_ReAddSameKey_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_ReAddSameKey_Test_test_info_() {
    *SwissNameDictionaryTest_ReAddSameKey_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_55e8);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReAddSameKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_55e8::release({
                *t_4.p() = make_unique_7918();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_ReAddSameKey_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_RehashInplace_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_RehashInplace_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_RehashInplace_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_RehashInplace_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_RehashInplace_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_RehashInplace_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_RehashInplace_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_RehashInplace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_RehashInplace_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_RehashInplace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_RehashInplace_Test_vtable {
        destroy: SwissNameDictionaryTest_RehashInplace_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_RehashInplace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_RehashInplace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_RehashInplace_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_RehashInplace_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestRehashInplace(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_RehashInplace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_RehashInplace_Test_test_info_() {
    *SwissNameDictionaryTest_RehashInplace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b98);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RehashInplace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_4b98::release({
                *t_4.p() = make_unique_18e2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_RehashInplace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_Resize1_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_Resize1_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_Resize1_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_Resize1_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_Resize1_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_Resize1_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_Resize1_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_Resize1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_Resize1_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_Resize1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_Resize1_Test_vtable {
        destroy: SwissNameDictionaryTest_Resize1_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_Resize1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_Resize1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_Resize1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_Resize1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestResize1(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_Resize1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_Resize1_Test_test_info_() {
    *SwissNameDictionaryTest_Resize1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1653);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Resize1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_1653::release({
                *t_4.p() = make_unique_1b58();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_Resize1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_Resize2_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_Resize2_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_Resize2_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_Resize2_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_Resize2_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_Resize2_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_Resize2_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_Resize2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_Resize2_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_Resize2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_Resize2_Test_vtable {
        destroy: SwissNameDictionaryTest_Resize2_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_Resize2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_Resize2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_Resize2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_Resize2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestResize2(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_Resize2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_Resize2_Test_test_info_() {
    *SwissNameDictionaryTest_Resize2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f615);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Resize2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_f615::release({
                *t_4.p() = make_unique_d4e0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_Resize2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_SameH2_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_SameH2_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_SameH2_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_SameH2_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_SameH2_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_SameH2_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_SameH2_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_SameH2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_SameH2_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_SameH2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_SameH2_Test_vtable {
        destroy: SwissNameDictionaryTest_SameH2_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_SameH2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_SameH2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_SameH2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_SameH2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestSameH2(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_SameH2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_SameH2_Test_test_info_() {
    *SwissNameDictionaryTest_SameH2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3ff2);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SameH2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_3ff2::release({
                *t_4.p() = make_unique_be90();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_SameH2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_ShrinkOnDelete_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_ShrinkOnDelete_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_ShrinkOnDelete_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_ShrinkOnDelete_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_ShrinkOnDelete_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_ShrinkOnDelete_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_ShrinkOnDelete_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_ShrinkOnDelete_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_ShrinkOnDelete_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_ShrinkOnDelete_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_ShrinkOnDelete_Test_vtable {
        destroy: SwissNameDictionaryTest_ShrinkOnDelete_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_ShrinkOnDelete_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_ShrinkOnDelete_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_ShrinkOnDelete_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_ShrinkOnDelete_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestShrinkOnDelete(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_ShrinkOnDelete_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_ShrinkOnDelete_Test_test_info_() {
    *SwissNameDictionaryTest_ShrinkOnDelete_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6d0c);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ShrinkOnDelete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_6d0c::release({
                *t_4.p() = make_unique_fd99();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_ShrinkOnDelete_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_ShrinkToInitial_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_ShrinkToInitial_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_ShrinkToInitial_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_ShrinkToInitial_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_ShrinkToInitial_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_ShrinkToInitial_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_ShrinkToInitial_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_ShrinkToInitial_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_ShrinkToInitial_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_ShrinkToInitial_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_ShrinkToInitial_Test_vtable {
        destroy: SwissNameDictionaryTest_ShrinkToInitial_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_ShrinkToInitial_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_ShrinkToInitial_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_ShrinkToInitial_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_ShrinkToInitial_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestShrinkToInitial(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_ShrinkToInitial_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_ShrinkToInitial_Test_test_info_() {
    *SwissNameDictionaryTest_ShrinkToInitial_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8508_18508);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ShrinkToInitial".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            __Cr_unique_ptr_8508_18508::release({
                *t_4.p() = make_unique_7ddb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_ShrinkToInitial_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_Shrink_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_Shrink_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_Shrink_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_Shrink_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_Shrink_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_Shrink_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_Shrink_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_Shrink_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_Shrink_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_Shrink_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_Shrink_Test_vtable {
        destroy: SwissNameDictionaryTest_Shrink_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_Shrink_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_Shrink_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_Shrink_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_Shrink_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestShrink(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_Shrink_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_Shrink_Test_test_info_() {
    *SwissNameDictionaryTest_Shrink_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9cea);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Shrink".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_9cea::release({
                *t_4.p() = make_unique_5079();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_Shrink_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_SimpleAdd_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_SimpleAdd_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_SimpleAdd_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_SimpleAdd_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_SimpleAdd_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_SimpleAdd_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_SimpleAdd_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_SimpleAdd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_SimpleAdd_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_SimpleAdd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_SimpleAdd_Test_vtable {
        destroy: SwissNameDictionaryTest_SimpleAdd_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_SimpleAdd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_SimpleAdd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_SimpleAdd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_SimpleAdd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestSimpleAdd(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_SimpleAdd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_SimpleAdd_Test_test_info_() {
    *SwissNameDictionaryTest_SimpleAdd_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2bc4);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_2bc4::release({
                *t_4.p() = make_unique_5d8c();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_SimpleAdd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_SimpleDelete_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_SimpleDelete_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_SimpleDelete_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_SimpleDelete_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_SimpleDelete_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_SimpleDelete_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_SimpleDelete_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_SimpleDelete_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_SimpleDelete_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_SimpleDelete_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_SimpleDelete_Test_vtable {
        destroy: SwissNameDictionaryTest_SimpleDelete_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_SimpleDelete_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_SimpleDelete_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_SimpleDelete_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_SimpleDelete_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestSimpleDelete(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_SimpleDelete_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_SimpleDelete_Test_test_info_() {
    *SwissNameDictionaryTest_SimpleDelete_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8b45);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleDelete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_8b45::release({
                *t_4.p() = make_unique_304a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_SimpleDelete_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_SimpleUpdate_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_SimpleUpdate_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_SimpleUpdate_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_SimpleUpdate_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_SimpleUpdate_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_SimpleUpdate_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_SimpleUpdate_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_SimpleUpdate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_SimpleUpdate_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_SimpleUpdate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_SimpleUpdate_Test_vtable {
        destroy: SwissNameDictionaryTest_SimpleUpdate_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_SimpleUpdate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_SimpleUpdate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_SimpleUpdate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_SimpleUpdate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestSimpleUpdate(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_SimpleUpdate_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_SimpleUpdate_Test_test_info_() {
    *SwissNameDictionaryTest_SimpleUpdate_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_57a2_f57a2);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleUpdate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            __Cr_unique_ptr_57a2_f57a2::release({
                *t_4.p() = make_unique_49aa();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_SimpleUpdate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_UpdateAtBoundaries_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_UpdateAtBoundaries_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_UpdateAtBoundaries_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_UpdateAtBoundaries_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_UpdateAtBoundaries_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_UpdateAtBoundaries_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_UpdateAtBoundaries_Test),
    pub Setup:
        unsafe fn(*mut SwissNameDictionaryTest_UpdateAtBoundaries_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_UpdateAtBoundaries_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_UpdateAtBoundaries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_UpdateAtBoundaries_Test_vtable {
        destroy: SwissNameDictionaryTest_UpdateAtBoundaries_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_UpdateAtBoundaries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_UpdateAtBoundaries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_UpdateAtBoundaries_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_UpdateAtBoundaries_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestUpdateAtBoundaries(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_UpdateAtBoundaries_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_UpdateAtBoundaries_Test_test_info_() {
    *SwissNameDictionaryTest_UpdateAtBoundaries_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_84c8_384c8);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UpdateAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            __Cr_unique_ptr_84c8_384c8::release({
                *t_4.p() = make_unique_ff23();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_UpdateAtBoundaries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_WrapAround_Test {
    pub base: internal_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTest_WrapAround_Test_vtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTest_WrapAround_Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTest_WrapAround_Test),
    pub SetUp: unsafe fn(*mut SwissNameDictionaryTest_WrapAround_Test),
    pub TearDown: unsafe fn(*mut SwissNameDictionaryTest_WrapAround_Test),
    pub TestBody: unsafe fn(*mut SwissNameDictionaryTest_WrapAround_Test),
    pub Setup: unsafe fn(*mut SwissNameDictionaryTest_WrapAround_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SwissNameDictionaryTest_WrapAround_Test_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTest_WrapAround_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTest_WrapAround_Test_vtable {
        destroy: SwissNameDictionaryTest_WrapAround_Test::dtor,
        delete: |p0| unsafe {
            SwissNameDictionaryTest_WrapAround_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SwissNameDictionaryTest_WrapAround_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SwissNameDictionaryTest_WrapAround_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const SwissNameDictionaryTest_WrapAround_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SharedSwissTableTests_RuntimeTestRunner::TestWrapAround(v8_TestWithIsolate::i_isolate(
            this as *const v8_TestWithIsolate,
        ));
    }
}

pub static SwissNameDictionaryTest_WrapAround_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SwissNameDictionaryTest_WrapAround_Test_test_info_() {
    *SwissNameDictionaryTest_WrapAround_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2638);
        string::ctor_0(t_1.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WrapAround".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            internal_SuiteApiResolver_TestWithIsolate_ac8b2::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_2638::release({
                *t_4.p() = __Cr_make_unique_85da_712_285da();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTest_WrapAround_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate); }
}
