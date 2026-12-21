// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-name-dictionary-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrSwissNameDictionaryTestAddAtBoundariesTest, UniquePtrSwissNameDictionaryTestAllocationTest,
    UniquePtrSwissNameDictionaryTestAtFullCapacityTest, UniquePtrSwissNameDictionaryTestBeyondInitialGroupTest,
    UniquePtrSwissNameDictionaryTestCapacityForTest, UniquePtrSwissNameDictionaryTestCopyTest,
    UniquePtrSwissNameDictionaryTestDeleteAtBoundariesTest, UniquePtrSwissNameDictionaryTestEmptyTest,
    UniquePtrSwissNameDictionaryTestEnumerationOrderTest, UniquePtrSwissNameDictionaryTestMaxUsableCapacityTest,
    UniquePtrSwissNameDictionaryTestOverwritePresentAtBoundariesTest, UniquePtrSwissNameDictionaryTestReAddSameKeyTest,
    UniquePtrSwissNameDictionaryTestRehashInplaceTest, UniquePtrSwissNameDictionaryTestResize1Test,
    UniquePtrSwissNameDictionaryTestResize2Test, UniquePtrSwissNameDictionaryTestSameH2Test,
    UniquePtrSwissNameDictionaryTestShrinkOnDeleteTest, UniquePtrSwissNameDictionaryTestShrinkTest,
    UniquePtrSwissNameDictionaryTestShrinkToInitialTest, UniquePtrSwissNameDictionaryTestSimpleAddTest,
    UniquePtrSwissNameDictionaryTestSimpleDeleteTest, UniquePtrSwissNameDictionaryTestSimpleUpdateTest,
    UniquePtrSwissNameDictionaryTestSizeForTest, UniquePtrSwissNameDictionaryTestUpdateAtBoundariesTest,
    UniquePtrSwissNameDictionaryTestWrapAroundTest, allocator, make_unique,
};
use crate::lib::optional::{FakeH1Opt, FakeH2Opt, optional_2};
use crate::lib::string::string;
use crate::lib::unordered_map::KeyCache;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_eq, check_implies, check_lt, cmp_eq_impl_object, v8_fatal};
use crate::src::common::globals::{AllocationHint, AllocationType, TAGGED_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::objects::swiss_name_dictionary_infra::{Key, create_key_with_hash};
use crate::test_::unittests::objects::swiss_name_dictionary_shared_tests::SharedSwissTableTests;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

/// Executes tests by executing C++ versions of dictionary operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeTestRunner {
    pub table: DirectHandle<SwissNameDictionary>,
    pub isolate: Ptr<Isolate>,
    pub keys: Ptr<KeyCache>,
}

impl RuntimeTestRunner {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, initial_capacity: u32, keys: Ptr<KeyCache>) -> Self {
        let mut this = Self { table: DirectHandle::new(), isolate, keys };
        this.table = <DirectHandle<SwissNameDictionary>>::from_handle(
            isolate
                .factory()
                .new_swiss_name_dictionary_with_capacity::<Isolate>(initial_capacity, AllocationType::Young),
        );
        this
    }

    /// The runtime implementations does not depend on the CPU features and
    /// therefore always work.
    #[inline]
    pub unsafe fn is_enabled() -> bool { true }

    pub unsafe fn add(
        &self,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
    ) {
        let updated_table =
            SwissNameDictionary::add_direct_handle(self.isolate, self.table, key, value, details, Ptr::null());
        self.m().table = updated_table;
    }

    pub unsafe fn find_entry(&self, key: DirectHandle<Name>) -> InternalIndex {
        self.table.find_entry_direct_handle(self.isolate, DirectHandle::from_direct_handle_name(key))
    }

    /// Retrieves data associated with |entry|, which must be an index pointing to
    /// an existing entry. The returned array contains key, value, property details
    /// in that order.
    pub unsafe fn get_data(&self, entry: InternalIndex) -> DirectHandle<FixedArray> {
        if entry.is_found() {
            let data = <DirectHandle<FixedArray>>::from_handle(self.isolate.factory().new_fixed_array(
                3,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            data.set_value(0, self.table.key_at_internal_index(entry), DEFAULT_MODE);
            data.set_value(1, self.table.value_at(entry), DEFAULT_MODE);
            data.set(2, self.table.details_at_internal_index(entry).as_smi());
            data
        } else {
            <DirectHandle<FixedArray>>::from_direct_handle_fixed_array_read_only(direct_handle_tagged(
                ReadOnlyRoots::from_isolate(self.isolate).empty_fixed_array(),
                self.isolate,
            ))
        }
    }

    /// Updates the value and property details of the given entry.
    pub unsafe fn put(
        &self,
        entry: InternalIndex,
        new_value: DirectHandle<Object, Handle<Object>>,
        new_details: PropertyDetails,
    ) {
        check!(entry.is_found(), c"entry.is_found()");
        self.table.value_at_put_internal_index(entry, new_value.deref_object());
        self.table.details_at_put_internal_index(entry, new_details);
    }

    pub unsafe fn delete(&self, entry: InternalIndex) {
        check!(entry.is_found(), c"entry.is_found()");
        self.m().table = SwissNameDictionary::delete_entry_direct_handle(self.isolate, self.table, entry);
    }

    /// Tests that the current table has the given capacity, and number of
    /// (deleted) elements, based on which optional values are present.
    pub unsafe fn check_counts(&self, capacity: optional_2<u32>, elements: optional_2<u32>, deleted: optional_2<u32>) {
        if capacity.has_value() {
            check_eq!(*capacity.value_mut(), self.table.capacity(), c"capacity.value() == table->Capacity()");
        }
        if elements.has_value() {
            check_eq!(
                *elements.value_mut(),
                self.table.number_of_elements(),
                c"elements.value() == table->NumberOfElements()"
            );
        }
        if deleted.has_value() {
            check_eq!(
                *deleted.value_mut(),
                self.table.number_of_deleted_elements(),
                c"deleted.value() == table->NumberOfDeletedElements()"
            );
        }
    }

    /// Checks that |expected_keys| contains exactly the keys in the current table,
    /// in the given order.
    pub unsafe fn check_enumeration_order(&self, expected_keys: Ptr<vector<string, allocator<string>>>) {
        let roots = ReadOnlyRoots::from_isolate(self.isolate);
        let mut i: usize = 0;
        let range = self.table.iterate_entries_ordered();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let index = begin.deref();
            let mut key = TaggedObject::new();
            if self.table.to_key_internal_index(roots, index, key.p()) {
                check_lt!(i, expected_keys.size(), c"i < expected_keys.size()");
                let expected_key = create_key_with_hash(
                    self.isolate,
                    self.keys,
                    Ptr::to(
                        &mut rt::scoped(Key {
                            str_: string::new_copy(expected_keys.index(i)),
                            h1_override: FakeH1Opt::new(),
                            h2_override: FakeH2Opt::new(),
                        })
                        .0,
                    ),
                );
                let _cmp = cmp_eq_impl_object(key, expected_key.deref());
                rt::check!(_cmp, v8_fatal, c"key == *expected_key");
                i = i.wrapping_add(1);
            }
            begin.inc();
        }
        check_eq!(i, expected_keys.size(), c"i == expected_keys.size()");
    }

    pub unsafe fn rehash_inplace(&self) { self.table.rehash(self.isolate); }

    pub unsafe fn shrink(&self) {
        self.m().table = SwissNameDictionary::shrink_direct_handle(self.isolate, self.table);
    }

    pub unsafe fn check_copy(&self) {
        let copy = SwissNameDictionary::shallow_copy(self.isolate, self.table);
        check!(self.table.equals_for_testing(copy.deref()), c"table->EqualsForTesting(*copy)");
    }

    pub unsafe fn verify_heap(&self) {}

    /// Just for debugging.
    pub unsafe fn print_table(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestCapacityForTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestCapacityForTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestCapacityForTest {
    pub unsafe fn test_body(&self) {
        let mut elements: u32 = 0;
        while elements <= 32 {
            let capacity = SwissNameDictionary::capacity_for(elements);
            if elements == 0 {
                check_eq!(0, capacity, c"0u == capacity");
            } else if elements <= 3 {
                check_eq!(4, capacity, c"4u == capacity");
            } else if elements == 4 {
                check_implies!(
                    SwissNameDictionary::GROUP_WIDTH == 8,
                    capacity == 8,
                    c"SwissNameDictionary::kGroupWidth == 8 implies capacity == 8"
                );
                check_implies!(
                    SwissNameDictionary::GROUP_WIDTH == 16,
                    capacity == 4,
                    c"SwissNameDictionary::kGroupWidth == 16 implies capacity == 4"
                );
            } else if elements <= 7 {
                check_eq!(8, capacity, c"8u == capacity");
            } else if elements <= 14 {
                check_eq!(16, capacity, c"16u == capacity");
            } else if elements <= 28 {
                check_eq!(32, capacity, c"32u == capacity");
            } else if elements <= 32 {
                check_eq!(64, capacity, c"64u == capacity");
            }
            elements += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"CapacityFor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 163)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 163), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 163), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestCapacityForTest>(TestFactoryImpl::<SwissNameDictionaryTestCapacityForTest>::new_swiss_name_dictionary_test_capacity_for_test())).0).release().cast())
    };
}

impl SwissNameDictionaryTestCapacityForTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_CAPACITY_FOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestCapacityForTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestCapacityForTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestCapacityForTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestCapacityForTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestCapacityForTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestCapacityForTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestCapacityForTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_CAPACITY_FOR_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestCapacityForTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestCapacityForTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestMaxUsableCapacityTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestMaxUsableCapacityTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestMaxUsableCapacityTest {
    pub unsafe fn test_body(&self) {
        check_eq!(0, SwissNameDictionary::max_usable_capacity(0), c"0u == SwissNameDictionary::MaxUsableCapacity(0)");
        check_implies!(
            SwissNameDictionary::GROUP_WIDTH == 8,
            SwissNameDictionary::max_usable_capacity(4) == 3,
            c"SwissNameDictionary::kGroupWidth == 8 implies SwissNameDictionary::MaxUsableCapacity(4) == 3"
        );
        check_implies!(
            SwissNameDictionary::GROUP_WIDTH == 16,
            SwissNameDictionary::max_usable_capacity(4) == 4,
            c"SwissNameDictionary::kGroupWidth == 16 implies SwissNameDictionary::MaxUsableCapacity(4) == 4"
        );
        check_eq!(7, SwissNameDictionary::max_usable_capacity(8), c"7u == SwissNameDictionary::MaxUsableCapacity(8)");
        check_eq!(
            14,
            SwissNameDictionary::max_usable_capacity(16),
            c"14u == SwissNameDictionary::MaxUsableCapacity(16)"
        );
        check_eq!(
            28,
            SwissNameDictionary::max_usable_capacity(32),
            c"28u == SwissNameDictionary::MaxUsableCapacity(32)"
        );
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_MAX_USABLE_CAPACITY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_max_usable_capacity_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_MAX_USABLE_CAPACITY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"MaxUsableCapacity".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 185)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 185), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 185), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestMaxUsableCapacityTest>(TestFactoryImpl::<SwissNameDictionaryTestMaxUsableCapacityTest>::new_swiss_name_dictionary_test_max_usable_capacity_test())).0).release().cast())
    };
}

impl SwissNameDictionaryTestMaxUsableCapacityTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_MAX_USABLE_CAPACITY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestMaxUsableCapacityTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestMaxUsableCapacityTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestMaxUsableCapacityTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestMaxUsableCapacityTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestMaxUsableCapacityTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestMaxUsableCapacityTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestMaxUsableCapacityTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_MAX_USABLE_CAPACITY_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestMaxUsableCapacityTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestMaxUsableCapacityTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestSizeForTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestSizeForTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestSizeForTest {
    pub unsafe fn test_body(&self) {
        // prefix:
        // capacity:
        // meta table:
        let baseline = (size_of::<HeapObject>() + 4 + 4 + TAGGED_SIZE as usize) as u32;
        // ctrl table:
        let size_0 = baseline + SwissNameDictionary::GROUP_WIDTH;
        // data table:
        // ctrl table:
        // property details table:
        let size_4 = baseline + (4 * 2 * TAGGED_SIZE) as u32 + 4 + SwissNameDictionary::GROUP_WIDTH + 4;
        // data table:
        // ctrl table:
        // property details table:
        let size_8 = baseline + (8 * 2 * TAGGED_SIZE) as u32 + 8 + SwissNameDictionary::GROUP_WIDTH + 8;
        check_eq!(SwissNameDictionary::size_for(0), size_0, c"SwissNameDictionary::SizeFor(0) == size_0");
        check_eq!(SwissNameDictionary::size_for(4), size_4, c"SwissNameDictionary::SizeFor(4) == size_4");
        check_eq!(SwissNameDictionary::size_for(8), size_8, c"SwissNameDictionary::SizeFor(8) == size_8");
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_SIZE_FOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_size_for_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_SIZE_FOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SizeFor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    196,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                196,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                196,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestSizeForTest>(
                    TestFactoryImpl::<SwissNameDictionaryTestSizeForTest>::new_swiss_name_dictionary_test_size_for_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SwissNameDictionaryTestSizeForTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_SIZE_FOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestSizeForTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestSizeForTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestSizeForTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestSizeForTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestSizeForTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestSizeForTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestSizeForTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_SIZE_FOR_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestSizeForTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestSizeForTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
/// they were defined in this file, using the RuntimeTestRunner. See comments in
/// swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
/// for details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestAddAtBoundariesTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestAddAtBoundariesTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestAddAtBoundariesTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_add_at_boundaries(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_ADD_AT_BOUNDARIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_add_at_boundaries_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_ADD_AT_BOUNDARIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddAtBoundaries".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestAddAtBoundariesTest>(TestFactoryImpl::<SwissNameDictionaryTestAddAtBoundariesTest>::new_swiss_name_dictionary_test_add_at_boundaries_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestAllocationTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestAllocationTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestAllocationTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_allocation(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_ALLOCATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_allocation_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_ALLOCATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"Allocation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestAllocationTest>(TestFactoryImpl::<SwissNameDictionaryTestAllocationTest>::new_swiss_name_dictionary_test_allocation_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestAtFullCapacityTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestAtFullCapacityTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestAtFullCapacityTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_at_full_capacity(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_AT_FULL_CAPACITY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_at_full_capacity_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_AT_FULL_CAPACITY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"AtFullCapacity".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestAtFullCapacityTest>(TestFactoryImpl::<SwissNameDictionaryTestAtFullCapacityTest>::new_swiss_name_dictionary_test_at_full_capacity_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestBeyondInitialGroupTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestBeyondInitialGroupTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestBeyondInitialGroupTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_beyond_initial_group(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_BEYOND_INITIAL_GROUP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_beyond_initial_group_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_BEYOND_INITIAL_GROUP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"BeyondInitialGroup".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestBeyondInitialGroupTest>(TestFactoryImpl::<SwissNameDictionaryTestBeyondInitialGroupTest>::new_swiss_name_dictionary_test_beyond_initial_group_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestCopyTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestCopyTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestCopyTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_copy(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_COPY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_copy_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_COPY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Copy".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    234,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                234,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                234,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestCopyTest>(
                    TestFactoryImpl::<SwissNameDictionaryTestCopyTest>::new_swiss_name_dictionary_test_copy_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestDeleteAtBoundariesTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestDeleteAtBoundariesTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestDeleteAtBoundariesTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_delete_at_boundaries(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_DELETE_AT_BOUNDARIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_delete_at_boundaries_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_DELETE_AT_BOUNDARIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeleteAtBoundaries".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestDeleteAtBoundariesTest>(TestFactoryImpl::<SwissNameDictionaryTestDeleteAtBoundariesTest>::new_swiss_name_dictionary_test_delete_at_boundaries_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestEmptyTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestEmptyTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestEmptyTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_empty(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_empty_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Empty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    234,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                234,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                234,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestEmptyTest>(
                    TestFactoryImpl::<SwissNameDictionaryTestEmptyTest>::new_swiss_name_dictionary_test_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestEnumerationOrderTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestEnumerationOrderTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestEnumerationOrderTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_enumeration_order(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_ENUMERATION_ORDER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_enumeration_order_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_ENUMERATION_ORDER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"EnumerationOrder".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestEnumerationOrderTest>(TestFactoryImpl::<SwissNameDictionaryTestEnumerationOrderTest>::new_swiss_name_dictionary_test_enumeration_order_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestOverwritePresentAtBoundariesTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestOverwritePresentAtBoundariesTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestOverwritePresentAtBoundariesTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_overwrite_present_at_boundaries(TestWithIsolate::i_isolate(
            self,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_OVERWRITE_PRESENT_AT_BOUNDARIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_overwrite_present_at_boundaries_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_OVERWRITE_PRESENT_AT_BOUNDARIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"OverwritePresentAtBoundaries".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestOverwritePresentAtBoundariesTest>(TestFactoryImpl::<SwissNameDictionaryTestOverwritePresentAtBoundariesTest>::new_swiss_name_dictionary_test_overwrite_present_at_boundaries_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestReAddSameKeyTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestReAddSameKeyTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestReAddSameKeyTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_re_add_same_key(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_RE_ADD_SAME_KEY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_re_add_same_key_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_RE_ADD_SAME_KEY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReAddSameKey".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestReAddSameKeyTest>(TestFactoryImpl::<SwissNameDictionaryTestReAddSameKeyTest>::new_swiss_name_dictionary_test_re_add_same_key_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestRehashInplaceTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestRehashInplaceTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestRehashInplaceTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_rehash_inplace(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_REHASH_INPLACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_rehash_inplace_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_REHASH_INPLACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RehashInplace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestRehashInplaceTest>(TestFactoryImpl::<SwissNameDictionaryTestRehashInplaceTest>::new_swiss_name_dictionary_test_rehash_inplace_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestResize1Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestResize1Test, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestResize1Test {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_resize1(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_RESIZE1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_resize1_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_RESIZE1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Resize1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    234,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                234,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                234,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestResize1Test>(
                    TestFactoryImpl::<SwissNameDictionaryTestResize1Test>::new_swiss_name_dictionary_test_resize1_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestResize2Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestResize2Test, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestResize2Test {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_resize2(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_RESIZE2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_resize2_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_RESIZE2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Resize2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    234,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                234,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                234,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestResize2Test>(
                    TestFactoryImpl::<SwissNameDictionaryTestResize2Test>::new_swiss_name_dictionary_test_resize2_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestSameH2Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestSameH2Test, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestSameH2Test {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_same_h2(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_SAME_H2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_same_h2_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_SAME_H2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SameH2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    234,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                234,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                234,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestSameH2Test>(
                    TestFactoryImpl::<SwissNameDictionaryTestSameH2Test>::new_swiss_name_dictionary_test_same_h2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestShrinkOnDeleteTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestShrinkOnDeleteTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestShrinkOnDeleteTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_shrink_on_delete(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_SHRINK_ON_DELETE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_shrink_on_delete_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_SHRINK_ON_DELETE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"ShrinkOnDelete".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestShrinkOnDeleteTest>(TestFactoryImpl::<SwissNameDictionaryTestShrinkOnDeleteTest>::new_swiss_name_dictionary_test_shrink_on_delete_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestShrinkToInitialTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestShrinkToInitialTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestShrinkToInitialTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_shrink_to_initial(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_SHRINK_TO_INITIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_shrink_to_initial_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_SHRINK_TO_INITIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"ShrinkToInitial".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestShrinkToInitialTest>(TestFactoryImpl::<SwissNameDictionaryTestShrinkToInitialTest>::new_swiss_name_dictionary_test_shrink_to_initial_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestShrinkTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestShrinkTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestShrinkTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_shrink(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_SHRINK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_shrink_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_SHRINK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Shrink".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    234,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                234,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(),
                234,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestShrinkTest>(
                    TestFactoryImpl::<SwissNameDictionaryTestShrinkTest>::new_swiss_name_dictionary_test_shrink_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestSimpleAddTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestSimpleAddTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestSimpleAddTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_simple_add(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_SIMPLE_ADD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_simple_add_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_SIMPLE_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleAdd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestSimpleAddTest>(TestFactoryImpl::<SwissNameDictionaryTestSimpleAddTest>::new_swiss_name_dictionary_test_simple_add_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestSimpleDeleteTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestSimpleDeleteTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestSimpleDeleteTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_simple_delete(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_SIMPLE_DELETE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_simple_delete_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_SIMPLE_DELETE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleDelete".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestSimpleDeleteTest>(TestFactoryImpl::<SwissNameDictionaryTestSimpleDeleteTest>::new_swiss_name_dictionary_test_simple_delete_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestSimpleUpdateTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestSimpleUpdateTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestSimpleUpdateTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_simple_update(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_SIMPLE_UPDATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_simple_update_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_SIMPLE_UPDATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleUpdate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestSimpleUpdateTest>(TestFactoryImpl::<SwissNameDictionaryTestSimpleUpdateTest>::new_swiss_name_dictionary_test_simple_update_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestUpdateAtBoundariesTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestUpdateAtBoundariesTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestUpdateAtBoundariesTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_update_at_boundaries(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_UPDATE_AT_BOUNDARIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_update_at_boundaries_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_UPDATE_AT_BOUNDARIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"UpdateAtBoundaries".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestUpdateAtBoundariesTest>(TestFactoryImpl::<SwissNameDictionaryTestUpdateAtBoundariesTest>::new_swiss_name_dictionary_test_update_at_boundaries_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestWrapAroundTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(SwissNameDictionaryTestWrapAroundTest, base: InternalTestWithIsolate);

impl SwissNameDictionaryTestWrapAroundTest {
    pub unsafe fn test_body(&self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_wrap_around(TestWithIsolate::i_isolate(self));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_WRAP_AROUND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_wrap_around_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_WRAP_AROUND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SwissNameDictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"WrapAround".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 234)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".p(), 234), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSwissNameDictionaryTestWrapAroundTest>(TestFactoryImpl::<SwissNameDictionaryTestWrapAroundTest>::new_swiss_name_dictionary_test_wrap_around_test())).0).release().cast())
    };
}

impl SwissNameDictionaryTestAddAtBoundariesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_ADD_AT_BOUNDARIES_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestAllocationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_ALLOCATION_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestAtFullCapacityTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_AT_FULL_CAPACITY_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestBeyondInitialGroupTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_BEYOND_INITIAL_GROUP_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestCopyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_COPY_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestDeleteAtBoundariesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_DELETE_AT_BOUNDARIES_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_EMPTY_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestEnumerationOrderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_ENUMERATION_ORDER_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestOverwritePresentAtBoundariesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_OVERWRITE_PRESENT_AT_BOUNDARIES_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestReAddSameKeyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_RE_ADD_SAME_KEY_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestRehashInplaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_REHASH_INPLACE_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestResize1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_RESIZE1_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestResize2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_RESIZE2_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestSameH2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_SAME_H2_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestShrinkOnDeleteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_SHRINK_ON_DELETE_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestShrinkToInitialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_SHRINK_TO_INITIAL_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestShrinkTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_SHRINK_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestSimpleAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_SIMPLE_ADD_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestSimpleDeleteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_SIMPLE_DELETE_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestSimpleUpdateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_SIMPLE_UPDATE_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestUpdateAtBoundariesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_UPDATE_AT_BOUNDARIES_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

impl SwissNameDictionaryTestWrapAroundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SWISS_NAME_DICTIONARY_TEST_WRAP_AROUND_TEST_VTABLE));
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestAddAtBoundariesTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestAddAtBoundariesTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestAddAtBoundariesTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestAddAtBoundariesTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestAddAtBoundariesTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestAddAtBoundariesTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestAddAtBoundariesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_ADD_AT_BOUNDARIES_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestAddAtBoundariesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestAddAtBoundariesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestAllocationTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestAllocationTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestAllocationTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestAllocationTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestAllocationTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestAllocationTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestAllocationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_ALLOCATION_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestAllocationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestAllocationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestAtFullCapacityTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestAtFullCapacityTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestAtFullCapacityTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestAtFullCapacityTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestAtFullCapacityTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestAtFullCapacityTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestAtFullCapacityTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_AT_FULL_CAPACITY_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestAtFullCapacityTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestAtFullCapacityTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestBeyondInitialGroupTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestBeyondInitialGroupTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestBeyondInitialGroupTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestBeyondInitialGroupTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestBeyondInitialGroupTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestBeyondInitialGroupTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestBeyondInitialGroupTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_BEYOND_INITIAL_GROUP_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestBeyondInitialGroupTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestBeyondInitialGroupTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestCopyTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestCopyTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestCopyTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestCopyTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestCopyTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestCopyTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestCopyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_COPY_TEST_VTABLE: rt::Const<
    (rt::VTable<SwissNameDictionaryTestCopyTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestCopyTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestDeleteAtBoundariesTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestDeleteAtBoundariesTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestDeleteAtBoundariesTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestDeleteAtBoundariesTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestDeleteAtBoundariesTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestDeleteAtBoundariesTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestDeleteAtBoundariesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_DELETE_AT_BOUNDARIES_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestDeleteAtBoundariesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestDeleteAtBoundariesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestEmptyTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestEmptyTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestEmptyTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestEmptyTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestEmptyTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestEmptyTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestEnumerationOrderTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestEnumerationOrderTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestEnumerationOrderTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestEnumerationOrderTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestEnumerationOrderTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestEnumerationOrderTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestEnumerationOrderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_ENUMERATION_ORDER_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestEnumerationOrderTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestEnumerationOrderTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestOverwritePresentAtBoundariesTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestOverwritePresentAtBoundariesTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestOverwritePresentAtBoundariesTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestOverwritePresentAtBoundariesTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestOverwritePresentAtBoundariesTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestOverwritePresentAtBoundariesTest),
    pub setup:
        unsafe fn(*mut SwissNameDictionaryTestOverwritePresentAtBoundariesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_OVERWRITE_PRESENT_AT_BOUNDARIES_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestOverwritePresentAtBoundariesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestOverwritePresentAtBoundariesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestReAddSameKeyTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestReAddSameKeyTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestReAddSameKeyTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestReAddSameKeyTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestReAddSameKeyTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestReAddSameKeyTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestReAddSameKeyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_RE_ADD_SAME_KEY_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestReAddSameKeyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestReAddSameKeyTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestRehashInplaceTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestRehashInplaceTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestRehashInplaceTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestRehashInplaceTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestRehashInplaceTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestRehashInplaceTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestRehashInplaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_REHASH_INPLACE_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestRehashInplaceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestRehashInplaceTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestResize1TestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestResize1Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestResize1Test),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestResize1Test),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestResize1Test),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestResize1Test),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestResize1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_RESIZE1_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestResize1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestResize1TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestResize2TestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestResize2Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestResize2Test),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestResize2Test),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestResize2Test),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestResize2Test),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestResize2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_RESIZE2_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestResize2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestResize2TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestSameH2TestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestSameH2Test),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestSameH2Test),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestSameH2Test),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestSameH2Test),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestSameH2Test),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestSameH2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_SAME_H2_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestSameH2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestSameH2TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestShrinkOnDeleteTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestShrinkOnDeleteTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestShrinkOnDeleteTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestShrinkOnDeleteTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestShrinkOnDeleteTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestShrinkOnDeleteTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestShrinkOnDeleteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_SHRINK_ON_DELETE_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestShrinkOnDeleteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestShrinkOnDeleteTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestShrinkToInitialTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestShrinkToInitialTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestShrinkToInitialTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestShrinkToInitialTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestShrinkToInitialTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestShrinkToInitialTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestShrinkToInitialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_SHRINK_TO_INITIAL_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestShrinkToInitialTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestShrinkToInitialTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestShrinkTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestShrinkTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestShrinkTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestShrinkTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestShrinkTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestShrinkTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestShrinkTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_SHRINK_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestShrinkTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestShrinkTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestSimpleAddTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestSimpleAddTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestSimpleAddTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestSimpleAddTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestSimpleAddTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestSimpleAddTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestSimpleAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_SIMPLE_ADD_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestSimpleAddTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestSimpleAddTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestSimpleDeleteTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestSimpleDeleteTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestSimpleDeleteTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestSimpleDeleteTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestSimpleDeleteTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestSimpleDeleteTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestSimpleDeleteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_SIMPLE_DELETE_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestSimpleDeleteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestSimpleDeleteTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestSimpleUpdateTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestSimpleUpdateTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestSimpleUpdateTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestSimpleUpdateTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestSimpleUpdateTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestSimpleUpdateTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestSimpleUpdateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_SIMPLE_UPDATE_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestSimpleUpdateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestSimpleUpdateTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestUpdateAtBoundariesTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestUpdateAtBoundariesTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestUpdateAtBoundariesTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestUpdateAtBoundariesTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestUpdateAtBoundariesTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestUpdateAtBoundariesTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestUpdateAtBoundariesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_UPDATE_AT_BOUNDARIES_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestUpdateAtBoundariesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestUpdateAtBoundariesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestWrapAroundTestVtable {
    pub destroy: unsafe fn(*mut SwissNameDictionaryTestWrapAroundTest),
    pub delete: unsafe fn(*mut SwissNameDictionaryTestWrapAroundTest),
    pub set_up: unsafe fn(*mut SwissNameDictionaryTestWrapAroundTest),
    pub tear_down: unsafe fn(*mut SwissNameDictionaryTestWrapAroundTest),
    pub test_body: unsafe fn(*mut SwissNameDictionaryTestWrapAroundTest),
    pub setup: unsafe fn(*mut SwissNameDictionaryTestWrapAroundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SWISS_NAME_DICTIONARY_TEST_WRAP_AROUND_TEST_VTABLE: rt::Const<(
    rt::VTable<SwissNameDictionaryTestWrapAroundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SwissNameDictionaryTestWrapAroundTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
