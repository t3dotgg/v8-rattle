// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-name-dictionary-unittest.cc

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
use crate::lib::optional::optional;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::UnorderedMapCachedKey;
use crate::lib::vector::VectorStringAllocator;
use crate::src::base::logging::{check, check_eq_2, check_eq_3, check_implies, check_lt_3, cmp_eq_impl_object, v8_fatal};
use crate::src::common::globals::{AllocationHint, AllocationType, TAGGED_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, direct_handle_tagged};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::swiss_name_dictionary::{IndexIterable, IndexIterator, SwissNameDictionary};
use crate::src::objects::tagged::{ReadOnly, TaggedFixedArrayReadOnly, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::objects::swiss_name_dictionary_csa_unittest::{
    Add, CheckCounts, CheckEnumerationOrder, Delete, FindEntry, GetData, Put, RehashInplace, Shrink, VerifyHeap,
};
use crate::test_::unittests::objects::swiss_name_dictionary_infra::{FakeH1, FakeH2, Key, create_key_with_hash};
use crate::test_::unittests::objects::swiss_name_dictionary_shared_tests::SharedSwissTableTests;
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

/// Executes tests by executing C++ versions of dictionary operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuntimeTestRunner {
    pub table: DirectHandle<SwissNameDictionary>,
    pub isolate: *mut Isolate,
    pub keys: *mut UnorderedMapCachedKey,
}

impl RuntimeTestRunner {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, initial_capacity: u32, keys: *mut UnorderedMapCachedKey) -> Self {
        let mut this = Self { table: DirectHandle::<SwissNameDictionary>::new(), isolate, keys };
        this.table = DirectHandle::<SwissNameDictionary>::from_handle(
            FactoryBase::<Factory>::new_swiss_name_dictionary_with_capacity::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                initial_capacity,
                AllocationType::Young,
            ),
        );
        this
    }

    /// The runtime implementations does not depend on the CPU features and
    /// therefore always work.
    #[inline]
    pub unsafe fn is_enabled() -> bool { true }

    pub unsafe fn add(this: *mut Self, key: DirectHandle<Name>, value: DirectHandle<Object>, details: PropertyDetails) {
        let updated_table = SwissNameDictionary::add_direct_handle(
            (*this).isolate,
            (*this).table,
            key,
            value,
            details,
            std::ptr::null_mut::<InternalIndex>(),
        );
        (*this).table = updated_table;
    }
}

impl Add for RuntimeTestRunner {
    #[inline(always)]
    unsafe fn add(this: *mut Self, key: DirectHandle<Name>, value: DirectHandle<Object>, details: PropertyDetails) {
        RuntimeTestRunner::add(this, key, value, details)
    }
}

impl RuntimeTestRunner {
    pub unsafe fn find_entry(this: *mut Self, key: DirectHandle<Name>) -> InternalIndex {
        SwissNameDictionary::find_entry_direct_handle(
            (*this).table.arrow().arrow().arrow(),
            (*this).isolate,
            DirectHandle::<Object>::from_direct_handle_name(key),
        )
    }
}

impl FindEntry for RuntimeTestRunner {
    #[inline(always)]
    unsafe fn find_entry(this: *mut Self, key: DirectHandle<Name>) -> InternalIndex {
        RuntimeTestRunner::find_entry(this, key)
    }
}

impl RuntimeTestRunner {
    /// Retrieves data associated with |entry|, which must be an index pointing to
    /// an existing entry. The returned array contains key, value, property details
    /// in that order.
    pub unsafe fn get_data(this: *mut Self, entry: InternalIndex) -> DirectHandle<FixedArray> {
        if entry.is_found() {
            let data = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                3,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                data.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                SwissNameDictionary::key_at_internal_index((*this).table.arrow().arrow().arrow(), entry),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                data.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                1,
                SwissNameDictionary::value_at((*this).table.arrow().arrow().arrow(), entry),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<FixedArray, Object>>::set(
                data.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                2,
                SwissNameDictionary::details_at_internal_index((*this).table.arrow().arrow().arrow(), entry).as_smi(),
            );
            data
        } else {
            DirectHandle::<FixedArray>::from_direct_handle_fixed_array_read_only(direct_handle_tagged::<
                TaggedFixedArrayReadOnly,
                ReadOnly<FixedArray>,
            >(
                ReadOnlyRoots::from_isolate((*this).isolate).empty_fixed_array(),
                (*this).isolate,
            ))
        }
    }
}

impl GetData for RuntimeTestRunner {
    #[inline(always)]
    unsafe fn get_data(this: *mut Self, entry: InternalIndex) -> DirectHandle<FixedArray> {
        RuntimeTestRunner::get_data(this, entry)
    }
}

impl RuntimeTestRunner {
    /// Updates the value and property details of the given entry.
    pub unsafe fn put(
        this: *mut Self,
        entry: InternalIndex,
        new_value: DirectHandle<Object>,
        new_details: PropertyDetails,
    ) {
        check!(entry.is_found(), c"entry.is_found()");
        SwissNameDictionary::value_at_put_internal_index(
            (*this).table.arrow().arrow().arrow(),
            entry,
            new_value.deref_object(),
        );
        SwissNameDictionary::details_at_put_internal_index((*this).table.arrow().arrow().arrow(), entry, new_details);
    }
}

impl Put for RuntimeTestRunner {
    #[inline(always)]
    unsafe fn put(
        this: *mut Self,
        entry: InternalIndex,
        new_value: DirectHandle<Object>,
        new_details: PropertyDetails,
    ) {
        RuntimeTestRunner::put(this, entry, new_value, new_details)
    }
}

impl RuntimeTestRunner {
    pub unsafe fn delete(this: *mut Self, entry: InternalIndex) {
        check!(entry.is_found(), c"entry.is_found()");
        (*this).table = SwissNameDictionary::delete_entry_direct_handle((*this).isolate, (*this).table, entry);
    }
}

impl Delete for RuntimeTestRunner {
    #[inline(always)]
    unsafe fn delete(this: *mut Self, entry: InternalIndex) { RuntimeTestRunner::delete(this, entry) }
}

impl RuntimeTestRunner {
    /// Tests that the current table has the given capacity, and number of
    /// (deleted) elements, based on which optional values are present.
    pub unsafe fn check_counts(
        this: *mut Self,
        mut capacity: optional<u32>,
        mut elements: optional<u32>,
        mut deleted: optional<u32>,
    ) {
        if capacity.base.base.base.base.base.has_value() {
            check_eq_2!(
                *optional::<u32>::value_mut(&raw mut capacity),
                SwissNameDictionary::capacity((*this).table.arrow().arrow().arrow()),
                c"capacity.value() == table->Capacity()"
            );
        }
        if elements.base.base.base.base.base.has_value() {
            check_eq_2!(
                *optional::<u32>::value_mut(&raw mut elements),
                SwissNameDictionary::number_of_elements((*this).table.arrow().arrow().arrow()),
                c"elements.value() == table->NumberOfElements()"
            );
        }
        if deleted.base.base.base.base.base.has_value() {
            check_eq_2!(
                *optional::<u32>::value_mut(&raw mut deleted),
                SwissNameDictionary::number_of_deleted_elements((*this).table.arrow().arrow().arrow()),
                c"deleted.value() == table->NumberOfDeletedElements()"
            );
        }
    }
}

impl CheckCounts for RuntimeTestRunner {
    #[inline(always)]
    unsafe fn check_counts(this: *mut Self, capacity: optional<u32>, elements: optional<u32>, deleted: optional<u32>) {
        RuntimeTestRunner::check_counts(this, capacity, elements, deleted)
    }
}

impl RuntimeTestRunner {
    /// Checks that |expected_keys| contains exactly the keys in the current table,
    /// in the given order.
    pub unsafe fn check_enumeration_order(this: *mut Self, expected_keys: *const VectorStringAllocator) {
        let roots = ReadOnlyRoots::from_isolate((*this).isolate);
        let mut i: usize = 0;
        let mut range = SwissNameDictionary::iterate_entries_ordered((*this).table.arrow().arrow().arrow());
        let mut begin = IndexIterable::begin(&raw mut range);
        let end = IndexIterable::end(&raw mut range);
        while begin.ne(end) {
            let index = IndexIterator::deref(&raw mut begin);
            let mut key = TaggedObject::new();
            if SwissNameDictionary::to_key_internal_index(
                (*this).table.arrow().arrow().arrow(),
                roots,
                index,
                &raw mut key,
            ) {
                check_lt_3!(i, VectorStringAllocator::size(expected_keys), c"i < expected_keys.size()");
                let expected_key: DirectHandle<Name> = {
                    rt::temp!(t, Key);
                    create_key_with_hash((*this).isolate, (*this).keys, {
                        let v = t.p();
                        <basic_string<i8>>::construct_copy(
                            &raw mut (*v).str_,
                            VectorStringAllocator::index_const(expected_keys, i),
                        );
                        (*v).h1_override = optional::<FakeH1>::new();
                        (*v).h2_override = optional::<FakeH2>::new();
                        t.live()
                    })
                };
                let _cmp = cmp_eq_impl_object::<Name>(key, expected_key.deref());
                rt::check!(_cmp, v8_fatal, c"key == *expected_key");
                i = i.wrapping_add(1);
            }
            IndexIterator::inc(&raw mut begin);
        }
        check_eq_3!(i, VectorStringAllocator::size(expected_keys), c"i == expected_keys.size()");
    }
}

impl CheckEnumerationOrder for RuntimeTestRunner {
    #[inline(always)]
    unsafe fn check_enumeration_order(this: *mut Self, expected_keys: *const VectorStringAllocator) {
        RuntimeTestRunner::check_enumeration_order(this, expected_keys)
    }
}

impl RuntimeTestRunner {
    pub unsafe fn rehash_inplace(this: *mut Self) {
        SwissNameDictionary::rehash_isolate((*this).table.arrow().arrow().arrow(), (*this).isolate);
    }
}

impl RehashInplace for RuntimeTestRunner {
    #[inline(always)]
    unsafe fn rehash_inplace(this: *mut Self) { RuntimeTestRunner::rehash_inplace(this) }
}

impl RuntimeTestRunner {
    pub unsafe fn shrink(this: *mut Self) {
        (*this).table = SwissNameDictionary::shrink_direct_handle((*this).isolate, (*this).table);
    }
}

impl Shrink for RuntimeTestRunner {
    #[inline(always)]
    unsafe fn shrink(this: *mut Self) { RuntimeTestRunner::shrink(this) }
}

impl RuntimeTestRunner {
    pub unsafe fn check_copy(this: *mut Self) {
        let copy = SwissNameDictionary::shallow_copy((*this).isolate, (*this).table);
        check!(
            SwissNameDictionary::equals_for_testing((*this).table.arrow().arrow().arrow(), copy.deref()),
            c"table->EqualsForTesting(*copy)"
        );
    }

    pub unsafe fn verify_heap(this: *mut Self) {}
}

impl VerifyHeap for RuntimeTestRunner {
    #[inline(always)]
    unsafe fn verify_heap(this: *mut Self) { RuntimeTestRunner::verify_heap(this) }
}

impl RuntimeTestRunner {
    /// Just for debugging.
    pub unsafe fn print_table(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestCapacityForTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestCapacityForTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut elements: u32 = 0;
        while elements <= 32 {
            let capacity = SwissNameDictionary::capacity_for(elements);
            if elements == 0 {
                check_eq_2!(0, capacity, c"0u == capacity");
            } else if elements <= 3 {
                check_eq_2!(4, capacity, c"4u == capacity");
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
                check_eq_2!(8, capacity, c"8u == capacity");
            } else if elements <= 14 {
                check_eq_2!(16, capacity, c"16u == capacity");
            } else if elements <= 28 {
                check_eq_2!(32, capacity, c"32u == capacity");
            } else if elements <= 32 {
                check_eq_2!(64, capacity, c"64u == capacity");
            }
            elements += 1;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestCapacityForTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CapacityFor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                163,
            ),
            UniquePtrSwissNameDictionaryTestCapacityForTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestCapacityForTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestCapacityForTest>::new_swiss_name_dictionary_test_capacity_for_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTestCapacityForTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_CAPACITY_FOR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestCapacityForTestVtable {
        destroy: SwissNameDictionaryTestCapacityForTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestCapacityForTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestCapacityForTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestMaxUsableCapacityTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestMaxUsableCapacityTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_eq_2!(0, SwissNameDictionary::max_usable_capacity(0), c"0u == SwissNameDictionary::MaxUsableCapacity(0)");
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
        check_eq_2!(7, SwissNameDictionary::max_usable_capacity(8), c"7u == SwissNameDictionary::MaxUsableCapacity(8)");
        check_eq_2!(
            14,
            SwissNameDictionary::max_usable_capacity(16),
            c"14u == SwissNameDictionary::MaxUsableCapacity(16)"
        );
        check_eq_2!(
            28,
            SwissNameDictionary::max_usable_capacity(32),
            c"28u == SwissNameDictionary::MaxUsableCapacity(32)"
        );
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_MAX_USABLE_CAPACITY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_max_usable_capacity_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_MAX_USABLE_CAPACITY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestMaxUsableCapacityTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MaxUsableCapacity".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    185,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                185,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                185,
            ),
            UniquePtrSwissNameDictionaryTestMaxUsableCapacityTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestMaxUsableCapacityTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestMaxUsableCapacityTest>::new_swiss_name_dictionary_test_max_usable_capacity_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTestMaxUsableCapacityTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_MAX_USABLE_CAPACITY_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestMaxUsableCapacityTestVtable {
        destroy: SwissNameDictionaryTestMaxUsableCapacityTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestMaxUsableCapacityTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestMaxUsableCapacityTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestSizeForTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestSizeForTest {
    pub unsafe fn test_body(this: *mut Self) {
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
        check_eq_2!(SwissNameDictionary::size_for(0), size_0, c"SwissNameDictionary::SizeFor(0) == size_0");
        check_eq_2!(SwissNameDictionary::size_for(4), size_4, c"SwissNameDictionary::SizeFor(4) == size_4");
        check_eq_2!(SwissNameDictionary::size_for(8), size_8, c"SwissNameDictionary::SizeFor(8) == size_8");
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_SIZE_FOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_size_for_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_SIZE_FOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestSizeForTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SizeFor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    196,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                196,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                196,
            ),
            UniquePtrSwissNameDictionaryTestSizeForTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestSizeForTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestSizeForTest>::new_swiss_name_dictionary_test_size_for_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTestSizeForTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_SIZE_FOR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestSizeForTestVtable {
        destroy: SwissNameDictionaryTestSizeForTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestSizeForTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestSizeForTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
/// they were defined in this file, using the RuntimeTestRunner. See comments in
/// swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
/// for details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestAddAtBoundariesTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestAddAtBoundariesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_add_at_boundaries(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_ADD_AT_BOUNDARIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_add_at_boundaries_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_ADD_AT_BOUNDARIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestAddAtBoundariesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestAddAtBoundariesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestAddAtBoundariesTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestAddAtBoundariesTest>::new_swiss_name_dictionary_test_add_at_boundaries_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestAllocationTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestAllocationTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_allocation(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_ALLOCATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_allocation_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_ALLOCATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestAllocationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Allocation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestAllocationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestAllocationTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestAllocationTest>::new_swiss_name_dictionary_test_allocation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestAtFullCapacityTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestAtFullCapacityTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_at_full_capacity(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_AT_FULL_CAPACITY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_at_full_capacity_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_AT_FULL_CAPACITY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestAtFullCapacityTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AtFullCapacity".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestAtFullCapacityTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestAtFullCapacityTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestAtFullCapacityTest>::new_swiss_name_dictionary_test_at_full_capacity_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestBeyondInitialGroupTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestBeyondInitialGroupTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_beyond_initial_group(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_BEYOND_INITIAL_GROUP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_beyond_initial_group_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_BEYOND_INITIAL_GROUP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestBeyondInitialGroupTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BeyondInitialGroup".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestBeyondInitialGroupTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestBeyondInitialGroupTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestBeyondInitialGroupTest>::new_swiss_name_dictionary_test_beyond_initial_group_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestCopyTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestCopyTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_copy(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_COPY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_copy_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_COPY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestCopyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Copy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestCopyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestCopyTest>>(
                    TestFactoryImplVtable::<SwissNameDictionaryTestCopyTest>::new_swiss_name_dictionary_test_copy_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestDeleteAtBoundariesTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestDeleteAtBoundariesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_delete_at_boundaries(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_DELETE_AT_BOUNDARIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_delete_at_boundaries_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_DELETE_AT_BOUNDARIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestDeleteAtBoundariesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeleteAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestDeleteAtBoundariesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestDeleteAtBoundariesTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestDeleteAtBoundariesTest>::new_swiss_name_dictionary_test_delete_at_boundaries_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestEmptyTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_empty(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_EMPTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_empty_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_EMPTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestEmptyTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestEmptyTest>::new_swiss_name_dictionary_test_empty_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestEnumerationOrderTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestEnumerationOrderTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_enumeration_order(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_ENUMERATION_ORDER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_enumeration_order_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_ENUMERATION_ORDER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestEnumerationOrderTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EnumerationOrder".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestEnumerationOrderTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestEnumerationOrderTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestEnumerationOrderTest>::new_swiss_name_dictionary_test_enumeration_order_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestOverwritePresentAtBoundariesTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestOverwritePresentAtBoundariesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_overwrite_present_at_boundaries(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_OVERWRITE_PRESENT_AT_BOUNDARIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_overwrite_present_at_boundaries_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_OVERWRITE_PRESENT_AT_BOUNDARIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestOverwritePresentAtBoundariesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OverwritePresentAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestOverwritePresentAtBoundariesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestOverwritePresentAtBoundariesTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestOverwritePresentAtBoundariesTest>::new_swiss_name_dictionary_test_overwrite_present_at_boundaries_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestReAddSameKeyTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestReAddSameKeyTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_re_add_same_key(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_RE_ADD_SAME_KEY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_re_add_same_key_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_RE_ADD_SAME_KEY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestReAddSameKeyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReAddSameKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestReAddSameKeyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestReAddSameKeyTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestReAddSameKeyTest>::new_swiss_name_dictionary_test_re_add_same_key_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestRehashInplaceTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestRehashInplaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_rehash_inplace(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_REHASH_INPLACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_rehash_inplace_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_REHASH_INPLACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestRehashInplaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RehashInplace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestRehashInplaceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestRehashInplaceTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestRehashInplaceTest>::new_swiss_name_dictionary_test_rehash_inplace_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestResize1Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestResize1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_resize1(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_RESIZE1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_resize1_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_RESIZE1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestResize1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Resize1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestResize1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestResize1Test>>(TestFactoryImplVtable::<SwissNameDictionaryTestResize1Test>::new_swiss_name_dictionary_test_resize1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestResize2Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestResize2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_resize2(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_RESIZE2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_resize2_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_RESIZE2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestResize2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Resize2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestResize2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestResize2Test>>(TestFactoryImplVtable::<SwissNameDictionaryTestResize2Test>::new_swiss_name_dictionary_test_resize2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestSameH2Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestSameH2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_same_h2(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_SAME_H2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_same_h2_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_SAME_H2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestSameH2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SameH2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestSameH2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestSameH2Test>>(TestFactoryImplVtable::<SwissNameDictionaryTestSameH2Test>::new_swiss_name_dictionary_test_same_h2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestShrinkOnDeleteTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestShrinkOnDeleteTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_shrink_on_delete(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_SHRINK_ON_DELETE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_shrink_on_delete_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_SHRINK_ON_DELETE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestShrinkOnDeleteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ShrinkOnDelete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestShrinkOnDeleteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestShrinkOnDeleteTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestShrinkOnDeleteTest>::new_swiss_name_dictionary_test_shrink_on_delete_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestShrinkToInitialTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestShrinkToInitialTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_shrink_to_initial(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_SHRINK_TO_INITIAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_shrink_to_initial_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_SHRINK_TO_INITIAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestShrinkToInitialTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ShrinkToInitial".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestShrinkToInitialTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestShrinkToInitialTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestShrinkToInitialTest>::new_swiss_name_dictionary_test_shrink_to_initial_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestShrinkTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestShrinkTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_shrink(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_SHRINK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_shrink_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_SHRINK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestShrinkTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Shrink".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestShrinkTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestShrinkTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestShrinkTest>::new_swiss_name_dictionary_test_shrink_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestSimpleAddTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestSimpleAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_simple_add(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_SIMPLE_ADD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_simple_add_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_SIMPLE_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestSimpleAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleAdd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestSimpleAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestSimpleAddTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestSimpleAddTest>::new_swiss_name_dictionary_test_simple_add_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestSimpleDeleteTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestSimpleDeleteTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_simple_delete(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_SIMPLE_DELETE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_simple_delete_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_SIMPLE_DELETE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestSimpleDeleteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleDelete".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestSimpleDeleteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestSimpleDeleteTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestSimpleDeleteTest>::new_swiss_name_dictionary_test_simple_delete_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestSimpleUpdateTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestSimpleUpdateTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_simple_update(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_SIMPLE_UPDATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_simple_update_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_SIMPLE_UPDATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestSimpleUpdateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleUpdate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestSimpleUpdateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestSimpleUpdateTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestSimpleUpdateTest>::new_swiss_name_dictionary_test_simple_update_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestUpdateAtBoundariesTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestUpdateAtBoundariesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_update_at_boundaries(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_UPDATE_AT_BOUNDARIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_update_at_boundaries_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_UPDATE_AT_BOUNDARIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestUpdateAtBoundariesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UpdateAtBoundaries".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestUpdateAtBoundariesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestUpdateAtBoundariesTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestUpdateAtBoundariesTest>::new_swiss_name_dictionary_test_update_at_boundaries_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionaryTestWrapAroundTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl SwissNameDictionaryTestWrapAroundTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
        SharedSwissTableTests::<RuntimeTestRunner>::test_wrap_around(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
    }
}

pub static SWISS_NAME_DICTIONARY_TEST_WRAP_AROUND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_swiss_name_dictionary_test_wrap_around_test_test_info() {
    *SWISS_NAME_DICTIONARY_TEST_WRAP_AROUND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSwissNameDictionaryTestWrapAroundTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SwissNameDictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WrapAround".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/swiss-name-dictionary-unittest.cc".as_ptr(),
                234,
            ),
            UniquePtrSwissNameDictionaryTestWrapAroundTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SwissNameDictionaryTestWrapAroundTest>>(TestFactoryImplVtable::<SwissNameDictionaryTestWrapAroundTest>::new_swiss_name_dictionary_test_wrap_around_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SwissNameDictionaryTestAddAtBoundariesTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_ADD_AT_BOUNDARIES_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestAllocationTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_ALLOCATION_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestAtFullCapacityTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_AT_FULL_CAPACITY_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestBeyondInitialGroupTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_BEYOND_INITIAL_GROUP_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestCopyTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_COPY_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestDeleteAtBoundariesTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_DELETE_AT_BOUNDARIES_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestEmptyTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestEnumerationOrderTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_ENUMERATION_ORDER_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestOverwritePresentAtBoundariesTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_OVERWRITE_PRESENT_AT_BOUNDARIES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestReAddSameKeyTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_RE_ADD_SAME_KEY_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestRehashInplaceTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_REHASH_INPLACE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestResize1Test {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_RESIZE1_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestResize2Test {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_RESIZE2_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestSameH2Test {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_SAME_H2_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestShrinkOnDeleteTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_SHRINK_ON_DELETE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestShrinkToInitialTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_SHRINK_TO_INITIAL_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestShrinkTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_SHRINK_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestSimpleAddTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_SIMPLE_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestSimpleDeleteTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_SIMPLE_DELETE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestSimpleUpdateTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_SIMPLE_UPDATE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestUpdateAtBoundariesTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_UPDATE_AT_BOUNDARIES_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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

impl SwissNameDictionaryTestWrapAroundTest {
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
            &raw const SWISS_NAME_DICTIONARY_TEST_WRAP_AROUND_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Executes the tests defined in swiss-name-dictionary-shared-tests.h as if
        // they were defined in this file, using the RuntimeTestRunner. See comments in
        // swiss-name-dictionary-shared-tests.h and in swiss-name-dictionary-infra.h
        // for details.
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestAddAtBoundariesTestVtable {
        destroy: SwissNameDictionaryTestAddAtBoundariesTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestAddAtBoundariesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestAddAtBoundariesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestAllocationTestVtable {
        destroy: SwissNameDictionaryTestAllocationTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestAllocationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestAllocationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestAtFullCapacityTestVtable {
        destroy: SwissNameDictionaryTestAtFullCapacityTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestAtFullCapacityTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestAtFullCapacityTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestBeyondInitialGroupTestVtable {
        destroy: SwissNameDictionaryTestBeyondInitialGroupTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestBeyondInitialGroupTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestBeyondInitialGroupTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestCopyTestVtable {
        destroy: SwissNameDictionaryTestCopyTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestCopyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestCopyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestDeleteAtBoundariesTestVtable {
        destroy: SwissNameDictionaryTestDeleteAtBoundariesTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestDeleteAtBoundariesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestDeleteAtBoundariesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestEmptyTestVtable {
        destroy: SwissNameDictionaryTestEmptyTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestEnumerationOrderTestVtable {
        destroy: SwissNameDictionaryTestEnumerationOrderTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestEnumerationOrderTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestEnumerationOrderTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestOverwritePresentAtBoundariesTestVtable {
        destroy: SwissNameDictionaryTestOverwritePresentAtBoundariesTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestOverwritePresentAtBoundariesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestOverwritePresentAtBoundariesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestReAddSameKeyTestVtable {
        destroy: SwissNameDictionaryTestReAddSameKeyTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestReAddSameKeyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestReAddSameKeyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestRehashInplaceTestVtable {
        destroy: SwissNameDictionaryTestRehashInplaceTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestRehashInplaceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestRehashInplaceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestResize1TestVtable {
        destroy: SwissNameDictionaryTestResize1Test::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestResize1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestResize1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestResize2TestVtable {
        destroy: SwissNameDictionaryTestResize2Test::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestResize2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestResize2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestSameH2TestVtable {
        destroy: SwissNameDictionaryTestSameH2Test::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestSameH2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestSameH2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestShrinkOnDeleteTestVtable {
        destroy: SwissNameDictionaryTestShrinkOnDeleteTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestShrinkOnDeleteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestShrinkOnDeleteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestShrinkToInitialTestVtable {
        destroy: SwissNameDictionaryTestShrinkToInitialTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestShrinkToInitialTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestShrinkToInitialTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestShrinkTestVtable {
        destroy: SwissNameDictionaryTestShrinkTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestShrinkTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestShrinkTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestSimpleAddTestVtable {
        destroy: SwissNameDictionaryTestSimpleAddTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestSimpleAddTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestSimpleAddTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestSimpleDeleteTestVtable {
        destroy: SwissNameDictionaryTestSimpleDeleteTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestSimpleDeleteTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestSimpleDeleteTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestSimpleUpdateTestVtable {
        destroy: SwissNameDictionaryTestSimpleUpdateTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestSimpleUpdateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestSimpleUpdateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestUpdateAtBoundariesTestVtable {
        destroy: SwissNameDictionaryTestUpdateAtBoundariesTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestUpdateAtBoundariesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestUpdateAtBoundariesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
    type_info: std::ptr::null(),
    slots: SwissNameDictionaryTestWrapAroundTestVtable {
        destroy: SwissNameDictionaryTestWrapAroundTest::destroy,
        delete: |p0| unsafe {
            SwissNameDictionaryTestWrapAroundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SwissNameDictionaryTestWrapAroundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
