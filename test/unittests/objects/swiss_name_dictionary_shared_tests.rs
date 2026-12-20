// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-name-dictionary-shared-tests.h

use crate::lib::functional::{function_116, function_117};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalStringBasicString, optional};
use crate::lib::string::{CharTraitsI8, add_str_move, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorPropertyDetails, VectorStringAllocator, VectorU32Allocator};
use crate::src::builtins::builtins_array_gen::Call;
use crate::src::common::globals::AllocationType;
use crate::src::copies::lib::string::add_string_string;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::heap::factory::Factory;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::{DONT_DELETE, PropertyCellType, PropertyDetails, PropertyKind};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::TaggedSmi;
use crate::test_::unittests::objects::swiss_name_dictionary_csa_unittest::{
    Add, CSATestRunner, CheckCounts, CheckEnumerationOrder, Delete, FindEntry, GetData, Put, RehashInplace, Shrink,
    VerifyHeap,
};
use crate::test_::unittests::objects::swiss_name_dictionary_infra::{
    DISTINCT_PROPERTY_DETAILS, FakeH1, FakeH2, INDEX_UNKNOWN, Key, NO_DETAILS, NO_UINT32, NO_VALUE, TestSequence,
};
use crate::test_::unittests::objects::swiss_name_dictionary_unittest::RuntimeTestRunner;
use crate::third_party::libc__::src::src::string::{to_string, to_string_u32};

/// This class contains test cases for SwissNameDictionary that can be executed
/// by different "test runners", which are supplied as a template parameter. The
/// TestRunner determines how the operations on dictionaries are actually
/// executed. Currently there are two TestRunners: RuntimeTestRunner calls C++
/// functions, whereas CSATestRunner executes dictionary operations by executing
/// CSA-generated code.
/// To execute the tests, use DEFINE_SHARED_SWISS_TABLE_TESTS (see below) with
/// an appropriate test fixture and TestRunner.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

//
// Helpers
//

/// We add this value when we want to create fake H1 values to prevent us from
/// accidentally creating an overall hash of 0, which is forbidden. Due to all
/// H1 values are used modulo the capacity of the table, this has no further
/// effects. Note that using just this value itself as an H1 value means that a
/// key will (try to) occupy bucket 0.
pub const BIG_MODULUS: u32 = 1 << 22;

impl<TestRunner: Copy> SharedSwissTableTests<TestRunner> {
    /// Returns elements from TS::distinct_property_details in a deterministic
    /// order. Subsequent calls with increasing |index| (and the same |offset|)
    /// will return pairwise different values until |index| has risen by more than
    /// {TS::distinct_property_details.size()}.
    #[inline]
    pub unsafe fn distinct_details(index: i32, offset: i32) -> PropertyDetails {
        let size = VectorPropertyDetails::size(DISTINCT_PROPERTY_DETAILS.p()) as i32;
        *VectorPropertyDetails::index_const(
            DISTINCT_PROPERTY_DETAILS.p(),
            rt::rem(index.wrapping_add(offset), size) as usize,
        )
    }

    /// Adds elements at the boundaries of the table, e.g. to buckets 0, 1,
    /// Capacity() - 2, and Capacity() - 1. (But only three of those if the table
    /// can't hold 4 elements without resizing).
    #[inline]
    pub unsafe fn add_at_boundaries(s: *mut TestSequence<TestRunner>)
    where
        TestRunner: CheckCounts + Add + VerifyHeap,
    {
        let capacity = (*s).initial_capacity;
        let mut interesting_indices = rt::room!(VectorU32Allocator);
        TestSequence::<TestRunner>::boundary_indices(&raw mut interesting_indices, capacity);
        let _interesting_indices = rt::guard(&raw mut interesting_indices);
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_ref(capacity),
            optional::<u32>::from_v_i32(0),
            optional::<u32>::from_v_i32(0),
        );
        let mut count: i32 = 0;
        for index in rt::values(
            VectorU32Allocator::begin(&raw mut interesting_indices).__i,
            VectorU32Allocator::end(&raw mut interesting_indices).__i,
        ) {
            let mut key = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut key, c"k".as_ptr(), {
                    to_string_u32(t.p(), index);
                    t.live()
                });
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut value, c"v".as_ptr(), {
                    to_string_u32(t.p(), index);
                    t.live()
                });
            }
            let _value = rt::guard(&raw mut value);
            let details = Self::distinct_details(count, 0);
            count = count.wrapping_add(1);
            {
                rt::temp!(t, Key);
                rt::temp!(t_2, OptionalStringBasicString);
                let v = t.p();
                <basic_string<i8>>::construct_copy(&raw mut (*v).str_, &raw const key);
                (*v).h1_override = optional::<FakeH1>::from_v(FakeH1::new(index.wrapping_add(BIG_MODULUS)));
                (*v).h2_override = optional::<FakeH2>::new();
                TestSequence::<TestRunner>::add_key(
                    s,
                    t.live(),
                    {
                        OptionalStringBasicString::construct_from_v_ref(t_2.p(), &raw mut value);
                        t_2.live()
                    },
                    optional::<PropertyDetails>::from_v_ref(details),
                );
            }
        }
        // We didn't want to cause a resize:
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_ref(capacity),
            optional::<u32>::new_2(),
            optional::<u32>::new_2(),
        );
    }

    /// Adds |count| entries to the table, using their unmodified hashes, of the
    /// form key_i -> (value_i, details_i), where key_i and value_i are build from
    /// appending the actual index (e.g., 0, ...., counts - 1) to |key_prefix| and
    /// |value_prefix|, respectively. The property details are taken from
    /// |distinct_property_details|.
    #[inline]
    pub unsafe fn add_multiple(
        s: *mut TestSequence<TestRunner>,
        count: u32,
        key_prefix: *mut basic_string<i8>,
        value_prefix: *mut basic_string<i8>,
    ) where
        TestRunner: Add + VerifyHeap,
    {
        for i in 0..count {
            let mut key = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                to_string_u32(t.p(), i);
                add_string_string(&raw mut key, key_prefix, t.live());
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                to_string_u32(t.p(), i);
                add_string_string(&raw mut value, value_prefix, t.live());
            }
            let _value = rt::guard(&raw mut value);
            let d = Self::distinct_details(i as i32, 0);
            {
                rt::temp!(t, Key);
                rt::temp!(t_2, OptionalStringBasicString);
                let v = t.p();
                <basic_string<i8>>::construct_copy(&raw mut (*v).str_, &raw const key);
                (*v).h1_override = optional::<FakeH1>::new();
                (*v).h2_override = optional::<FakeH2>::new();
                TestSequence::<TestRunner>::add_key(
                    s,
                    t.live(),
                    {
                        OptionalStringBasicString::construct_from_v_ref(t_2.p(), &raw mut value);
                        t_2.live()
                    },
                    optional::<PropertyDetails>::from_v_ref(d),
                );
            }
        }
    }

    /// Checks that |count| entries exist, as they would have been added by a call
    /// to add_multiple with the same arguments.
    #[inline]
    pub unsafe fn check_multiple(
        s: *mut TestSequence<TestRunner>,
        count: u32,
        key_prefix: *mut basic_string<i8>,
        value_prefix: *mut basic_string<i8>,
        details_offset: i32,
    ) where
        TestRunner: FindEntry + GetData + CheckEnumerationOrder,
    {
        rt::scoped!(VectorStringAllocator, expected_keys = VectorStringAllocator::new());
        for i in 0..count {
            let mut key = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                to_string_u32(t.p(), i);
                add_string_string(&raw mut key, key_prefix, t.live());
            }
            let _key = rt::guard(&raw mut key);
            VectorStringAllocator::push_back_string_basic_string_2(&raw mut expected_keys, &raw const key);
            let mut value = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                to_string_u32(t.p(), i);
                add_string_string(&raw mut value, value_prefix, t.live());
            }
            let _value = rt::guard(&raw mut value);
            let details_index = rt::rem(
                (details_offset as u32).wrapping_add(i) as usize,
                VectorPropertyDetails::size(DISTINCT_PROPERTY_DETAILS.p()),
            ) as i32;
            let d = *VectorPropertyDetails::index_const(DISTINCT_PROPERTY_DETAILS.p(), details_index as usize);
            {
                rt::temp!(t, Key);
                rt::temp!(t_2, OptionalStringBasicString);
                let v = t.p();
                <basic_string<i8>>::construct_copy(&raw mut (*v).str_, &raw const key);
                (*v).h1_override = optional::<FakeH1>::new();
                (*v).h2_override = optional::<FakeH2>::new();
                TestSequence::<TestRunner>::check_data_at_key_key(
                    s,
                    t.live(),
                    *INDEX_UNKNOWN.p(),
                    {
                        OptionalStringBasicString::construct_from_v_ref(t_2.p(), &raw mut value);
                        t_2.live()
                    },
                    optional::<PropertyDetails>::from_v_ref(d),
                );
            }
        }
        TestSequence::<TestRunner>::check_enumeration_order(s, &raw const expected_keys);
    }
}

impl SharedSwissTableTests<CSATestRunner> {
    //
    // Start of actual tests.
    //

    #[inline]
    pub unsafe fn test_allocation(isolate: *mut Isolate) {
        {
            rt::temp!(t, function_116);
            function_116::construct::<TestAllocationClosure<CSATestRunner>>(
                t.p(),
                TestAllocationClosure::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<CSATestRunner>::with_all_interesting_initial_capacities(isolate, t.live());
        }
    }

    /// Simple test for adding entries. Also uses non-Symbol keys and non-String
    /// values, which is not supported by the higher-level testing infrastructure.
    #[inline]
    pub unsafe fn test_simple_add(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_116);
            function_116::construct::<TestSimpleAddClosure<CSATestRunner>>(
                t.p(),
                TestSimpleAddClosure::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<CSATestRunner>::with_initial_capacity(isolate, 4, t.live());
        }
    }

    /// Simple test for updating existing entries. Also uses non-Symbol keys and
    /// non-String values, which is not supported by the higher-level testing
    /// infrastructure.
    #[inline]
    pub unsafe fn test_simple_update(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_116);
            function_116::construct::<TestSimpleUpdateClosure<CSATestRunner>>(
                t.p(),
                TestSimpleUpdateClosure::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<CSATestRunner>::with_initial_capacity(isolate, 4, t.live());
        }
    }

    /// Simple test for deleting existing entries. Also uses non-Symbol keys and
    /// non-String values, which is not supported by the higher-level testing
    /// infrastructure.
    #[inline]
    pub unsafe fn test_simple_delete(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_116);
            function_116::construct::<TestSimpleDeleteClosure<CSATestRunner>>(
                t.p(),
                TestSimpleDeleteClosure::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<CSATestRunner>::with_initial_capacity(isolate, 4, t.live());
        }
    }

    /// Adds entries that occupy the boundaries (first and last
    /// buckets) of the hash table.
    #[inline]
    pub unsafe fn test_add_at_boundaries(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_116);
            function_116::construct::<TestAddAtBoundariesClosure<CSATestRunner>>(
                t.p(),
                TestAddAtBoundariesClosure::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<CSATestRunner>::with_all_interesting_initial_capacities(isolate, t.live());
        }
    }

    /// Adds entries that occupy the boundaries of the hash table, then updates
    /// their values and property details.
    #[inline]
    pub unsafe fn test_update_at_boundaries(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_116);
            function_116::construct::<TestUpdateAtBoundariesClosure<CSATestRunner>>(
                t.p(),
                TestUpdateAtBoundariesClosure::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<CSATestRunner>::with_all_interesting_initial_capacities(isolate, t.live());
        }
    }

    /// Adds entries that occupy the boundaries of the hash table, then updates
    /// their values and property details.
    #[inline]
    pub unsafe fn test_delete_at_boundaries(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        // The maximum value of {TS::boundary_indices(capacity).size()} for any
        // |capacity|.
        let count: u32 = 4;
        // Due to shrink-on-delete, we create a new dictionary prior to each
        // deletion, so that we don't re-hash (which would defeat the purpose of
        // this test).
        let mut i: u32 = 0;
        while i < count {
            // In this iteration, we delete the i-th element of |boundary_indices|.

            {
                rt::temp!(t, function_116);
                function_116::construct::<TestDeleteAtBoundariesClosure<CSATestRunner>>(
                    t.p(),
                    TestDeleteAtBoundariesClosure::<CSATestRunner> { i: &raw mut i, _of: std::marker::PhantomData },
                );
                TestSequence::<CSATestRunner>::with_all_interesting_initial_capacities(isolate, t.live());
            }
            i = i.wrapping_add(1);
        }
    }

    /// Adds entries that occupy the boundaries of the hash table, then add
    /// further entries targeting the same buckets.
    #[inline]
    pub unsafe fn test_overwrite_present_at_boundaries(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_116);
            function_116::construct::<TestOverwritePresentAtBoundariesClosure<CSATestRunner>>(
                t.p(),
                TestOverwritePresentAtBoundariesClosure::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<CSATestRunner>::with_all_interesting_initial_capacities(isolate, t.live());
        }
    }

    #[inline]
    pub unsafe fn test_empty(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        {
            let mut t = rt::room!([u32; 1]);
            rt::temp!(t_3, VectorU32Allocator);
            rt::temp!(t_2, function_116);
            VectorU32Allocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<u32> {
                    __begin: {
                        t = [0];
                        &raw const t
                    } as *const u32,
                    __size: 1,
                },
            );
            TestSequence::<CSATestRunner>::with_initial_capacities(isolate, t_3.live(), {
                function_116::construct::<SharedSwissTableTestsTestEmptyClosure<CSATestRunner>>(
                    t_2.p(),
                    SharedSwissTableTestsTestEmptyClosure::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
                );
                t_2.live()
            });
        }
        {
            let mut t = rt::room!([u32; 1]);
            rt::temp!(t_2, VectorU32Allocator);
            rt::temp!(t_3, function_116);
            VectorU32Allocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<u32> {
                    __begin: {
                        t = [0];
                        &raw const t
                    } as *const u32,
                    __size: 1,
                },
            );
            TestSequence::<CSATestRunner>::with_initial_capacities(isolate, t_2.live(), {
                function_116::construct::<SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner>>(
                    t_3.p(),
                    SharedSwissTableTestsTestEmptyClosure_2::<CSATestRunner> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    },
                );
                t_3.live()
            });
        }
        {
            rt::temp!(t, function_116);
            function_116::construct::<SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner>>(
                t.p(),
                SharedSwissTableTestsTestEmptyClosure_3::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<CSATestRunner>::with_initial_capacity(isolate, 0, t.live());
        }
        // Inplace rehashing and shrinking don't have CSA versions.
        if TestSequence::<CSATestRunner>::is_runtime_test::<false>() {
            {
                rt::temp!(t, function_116);
                function_116::construct::<SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner>>(
                    t.p(),
                    SharedSwissTableTestsTestEmptyClosure_4::<CSATestRunner> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    },
                );
                TestSequence::<CSATestRunner>::with_initial_capacity(isolate, 0, t.live());
            }
            {
                rt::temp!(t, function_116);
                function_116::construct::<SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>>(
                    t.p(),
                    SharedSwissTableTestsTestEmptyClosure_5::<CSATestRunner> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    },
                );
                TestSequence::<CSATestRunner>::with_initial_capacity(isolate, 0, t.live());
            }
        }
    }

    /// We test that hash tables get resized/rehashed correctly by repeatedly
    /// adding an deleting elements.
    #[inline]
    pub unsafe fn test_resize1(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_116);
            function_116::construct::<TestResize1Closure<CSATestRunner>>(
                t.p(),
                TestResize1Closure::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<CSATestRunner>::with_initial_capacity(isolate, 0, t.live());
        }
    }

    /// Check that we resize exactly when expected.
    #[inline]
    pub unsafe fn test_resize2(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        {
            let mut t = rt::room!([u32; 4]);
            rt::temp!(t_3, VectorU32Allocator);
            rt::temp!(t_2, function_116);
            VectorU32Allocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<u32> {
                    __begin: {
                        t = [4, 8, 16, 128];
                        &raw const t
                    } as *const u32,
                    __size: 4,
                },
            );
            TestSequence::<CSATestRunner>::with_initial_capacities(isolate, t_3.live(), {
                function_116::construct::<TestResize2Closure<CSATestRunner>>(
                    t_2.p(),
                    TestResize2Closure::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
                );
                t_2.live()
            });
        }
    }

    /// There are certain capacities where we can fill every single bucket of the
    /// table before resizing (i.e., the max load factor is 100% for those
    /// particular configurations. Test that this works as intended.
    #[inline]
    pub unsafe fn test_at_full_capacity(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        // Determine those capacities, allowing 100% max load factor. We trust
        // max_usable_capacity to tell us which capacities that are (e.g., 4 and 8),
        // because we tested that function separately elsewhere.
        rt::scoped!(VectorU32Allocator, capacities_allowing_full_utilization = VectorU32Allocator::new());
        let mut c = SwissNameDictionary::INITIAL_CAPACITY;
        while c <= SwissNameDictionary::GROUP_WIDTH {
            if SwissNameDictionary::max_usable_capacity(c) == c {
                VectorU32Allocator::push_back(&raw mut capacities_allowing_full_utilization, c);
            }
            c = c.wrapping_mul(2);
        }
        {
            rt::temp!(t, function_116);
            function_116::construct::<TestAtFullCapacityClosure<CSATestRunner>>(
                t.p(),
                TestAtFullCapacityClosure::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<CSATestRunner>::with_initial_capacities(
                isolate,
                &raw const capacities_allowing_full_utilization,
                t.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn test_enumeration_order(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }

    /// Make sure that keys with colliding H1 and same H2 don't get mixed up.
    #[inline]
    pub unsafe fn test_same_h2(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        let mut i: u32 = 0;
        {
            rt::temp!(t, function_116);
            function_116::construct::<TestSameH2Closure<CSATestRunner>>(
                t.p(),
                TestSameH2Closure::<CSATestRunner> { i: &raw mut i, _of: std::marker::PhantomData },
            );
            TestSequence::<CSATestRunner>::with_all_interesting_initial_capacities(isolate, t.live());
        }
    }

    /// Check that we can delete a key and add it again.
    #[inline]
    pub unsafe fn test_re_add_same_key(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_116);
            function_116::construct::<TestReAddSameKeyClosure<CSATestRunner>>(
                t.p(),
                TestReAddSameKeyClosure::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<CSATestRunner>::with_initial_capacity(isolate, 4, t.live());
        }
    }

    /// Make sure that we continue probing if there is no match in the first
    /// group and that the quadratic probing for choosing subsequent groups to
    /// probe works as intended.
    #[inline]
    pub unsafe fn test_beyond_initial_group(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_116);
            function_116::construct::<TestBeyondInitialGroupClosure<CSATestRunner>>(
                t.p(),
                TestBeyondInitialGroupClosure::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<CSATestRunner>::with_initial_capacity(isolate, 128, t.live());
        }
    }

    /// Check that we correctly "wrap around" when probing the control table. This
    /// means that when we probe a group starting at a bucket such that there are
    /// fewer than GROUP_WIDTH buckets before the end of the control table, we
    /// (logically) continue at bucket 0. Note that actually, we use the copy of
    /// first group at the end of the control table.
    #[inline]
    pub unsafe fn test_wrap_around(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }

    #[inline]
    pub unsafe fn test_rehash_inplace(isolate: *mut Isolate) {
        // This test may fully fill the table and hardly depends on the underlying
        // shape (e.g., meta table structure). Thus not testing overly large
        // capacities.
        rt::object!(
            capacities_to_test = VectorU32Allocator::construct_from_initializer_list(initializer_list::<u32> {
                __begin: &[4u32, 8, 16, 128, 1024] as *const [u32; 5] as *const u32,
                __size: 5
            })
        );
        if TestSequence::<CSATestRunner>::is_runtime_test::<false>() {
            {
                rt::temp!(t, function_116);
                function_116::construct::<TestRehashInplaceClosure<CSATestRunner>>(
                    t.p(),
                    TestRehashInplaceClosure::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
                );
                TestSequence::<CSATestRunner>::with_initial_capacities(isolate, capacities_to_test, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn test_shrink(isolate: *mut Isolate) {
        if TestSequence::<CSATestRunner>::is_runtime_test::<false>() {
            {
                rt::temp!(t, function_116);
                function_116::construct::<TestShrinkClosure<CSATestRunner>>(
                    t.p(),
                    TestShrinkClosure::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
                );
                TestSequence::<CSATestRunner>::with_initial_capacity(isolate, 32, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn test_shrink_to_initial(isolate: *mut Isolate) {
        // When shrinking, we never go below SwissNameDictionary::INITIAL_CAPACITY.
        if TestSequence::<CSATestRunner>::is_runtime_test::<false>() {
            {
                rt::temp!(t, function_116);
                function_116::construct::<TestShrinkToInitialClosure<CSATestRunner>>(
                    t.p(),
                    TestShrinkToInitialClosure::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
                );
                TestSequence::<CSATestRunner>::with_initial_capacity(isolate, 8, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn test_shrink_on_delete(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_116);
            function_116::construct::<TestShrinkOnDeleteClosure<CSATestRunner>>(
                t.p(),
                TestShrinkOnDeleteClosure::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<CSATestRunner>::with_initial_capacity(isolate, 32, t.live());
        }
    }

    #[inline]
    pub unsafe fn test_copy(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }
}

impl SharedSwissTableTests<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn test_allocation(isolate: *mut Isolate) {
        {
            rt::temp!(t, function_117);
            function_117::construct::<TestAllocationClosure<RuntimeTestRunner>>(
                t.p(),
                TestAllocationClosure::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<RuntimeTestRunner>::with_all_interesting_initial_capacities(isolate, t.live());
        }
    }

    #[inline]
    pub unsafe fn test_simple_add(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_117);
            function_117::construct::<TestSimpleAddClosure<RuntimeTestRunner>>(
                t.p(),
                TestSimpleAddClosure::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<RuntimeTestRunner>::with_initial_capacity(isolate, 4, t.live());
        }
    }

    #[inline]
    pub unsafe fn test_simple_update(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_117);
            function_117::construct::<TestSimpleUpdateClosure<RuntimeTestRunner>>(
                t.p(),
                TestSimpleUpdateClosure::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<RuntimeTestRunner>::with_initial_capacity(isolate, 4, t.live());
        }
    }

    #[inline]
    pub unsafe fn test_simple_delete(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_117);
            function_117::construct::<TestSimpleDeleteClosure<RuntimeTestRunner>>(
                t.p(),
                TestSimpleDeleteClosure::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<RuntimeTestRunner>::with_initial_capacity(isolate, 4, t.live());
        }
    }

    #[inline]
    pub unsafe fn test_add_at_boundaries(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_117);
            function_117::construct::<TestAddAtBoundariesClosure<RuntimeTestRunner>>(
                t.p(),
                TestAddAtBoundariesClosure::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<RuntimeTestRunner>::with_all_interesting_initial_capacities(isolate, t.live());
        }
    }

    #[inline]
    pub unsafe fn test_update_at_boundaries(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_117);
            function_117::construct::<TestUpdateAtBoundariesClosure<RuntimeTestRunner>>(
                t.p(),
                TestUpdateAtBoundariesClosure::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<RuntimeTestRunner>::with_all_interesting_initial_capacities(isolate, t.live());
        }
    }

    #[inline]
    pub unsafe fn test_delete_at_boundaries(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        // The maximum value of {TS::boundary_indices(capacity).size()} for any
        // |capacity|.
        let count: u32 = 4;
        // Due to shrink-on-delete, we create a new dictionary prior to each
        // deletion, so that we don't re-hash (which would defeat the purpose of
        // this test).
        let mut i: u32 = 0;
        while i < count {
            // In this iteration, we delete the i-th element of |boundary_indices|.

            {
                rt::temp!(t, function_117);
                function_117::construct::<TestDeleteAtBoundariesClosure<RuntimeTestRunner>>(
                    t.p(),
                    TestDeleteAtBoundariesClosure::<RuntimeTestRunner> { i: &raw mut i, _of: std::marker::PhantomData },
                );
                TestSequence::<RuntimeTestRunner>::with_all_interesting_initial_capacities(isolate, t.live());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn test_overwrite_present_at_boundaries(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_117);
            function_117::construct::<TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>>(
                t.p(),
                TestOverwritePresentAtBoundariesClosure::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<RuntimeTestRunner>::with_all_interesting_initial_capacities(isolate, t.live());
        }
    }

    #[inline]
    pub unsafe fn test_empty(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        {
            let mut t = rt::room!([u32; 1]);
            rt::temp!(t_3, VectorU32Allocator);
            rt::temp!(t_2, function_117);
            VectorU32Allocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<u32> {
                    __begin: {
                        t = [0];
                        &raw const t
                    } as *const u32,
                    __size: 1,
                },
            );
            TestSequence::<RuntimeTestRunner>::with_initial_capacities(isolate, t_3.live(), {
                function_117::construct::<SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>>(
                    t_2.p(),
                    SharedSwissTableTestsTestEmptyClosure::<RuntimeTestRunner> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    },
                );
                t_2.live()
            });
        }
        {
            let mut t = rt::room!([u32; 1]);
            rt::temp!(t_2, VectorU32Allocator);
            rt::temp!(t_3, function_117);
            VectorU32Allocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<u32> {
                    __begin: {
                        t = [0];
                        &raw const t
                    } as *const u32,
                    __size: 1,
                },
            );
            TestSequence::<RuntimeTestRunner>::with_initial_capacities(isolate, t_2.live(), {
                function_117::construct::<SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>>(
                    t_3.p(),
                    SharedSwissTableTestsTestEmptyClosure_2::<RuntimeTestRunner> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    },
                );
                t_3.live()
            });
        }
        {
            rt::temp!(t, function_117);
            function_117::construct::<SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>>(
                t.p(),
                SharedSwissTableTestsTestEmptyClosure_3::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<RuntimeTestRunner>::with_initial_capacity(isolate, 0, t.live());
        }
        // Inplace rehashing and shrinking don't have CSA versions.
        if TestSequence::<RuntimeTestRunner>::is_runtime_test::<true>() {
            {
                rt::temp!(t, function_117);
                function_117::construct::<SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>>(
                    t.p(),
                    SharedSwissTableTestsTestEmptyClosure_4::<RuntimeTestRunner> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    },
                );
                TestSequence::<RuntimeTestRunner>::with_initial_capacity(isolate, 0, t.live());
            }
            {
                rt::temp!(t, function_117);
                function_117::construct::<SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>>(
                    t.p(),
                    SharedSwissTableTestsTestEmptyClosure_5::<RuntimeTestRunner> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    },
                );
                TestSequence::<RuntimeTestRunner>::with_initial_capacity(isolate, 0, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn test_resize1(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_117);
            function_117::construct::<TestResize1Closure<RuntimeTestRunner>>(
                t.p(),
                TestResize1Closure::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<RuntimeTestRunner>::with_initial_capacity(isolate, 0, t.live());
        }
    }

    #[inline]
    pub unsafe fn test_resize2(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        {
            let mut t = rt::room!([u32; 4]);
            rt::temp!(t_3, VectorU32Allocator);
            rt::temp!(t_2, function_117);
            VectorU32Allocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<u32> {
                    __begin: {
                        t = [4, 8, 16, 128];
                        &raw const t
                    } as *const u32,
                    __size: 4,
                },
            );
            TestSequence::<RuntimeTestRunner>::with_initial_capacities(isolate, t_3.live(), {
                function_117::construct::<TestResize2Closure<RuntimeTestRunner>>(
                    t_2.p(),
                    TestResize2Closure::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData },
                );
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn test_at_full_capacity(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        // Determine those capacities, allowing 100% max load factor. We trust
        // max_usable_capacity to tell us which capacities that are (e.g., 4 and 8),
        // because we tested that function separately elsewhere.
        rt::scoped!(VectorU32Allocator, capacities_allowing_full_utilization = VectorU32Allocator::new());
        let mut c = SwissNameDictionary::INITIAL_CAPACITY;
        while c <= SwissNameDictionary::GROUP_WIDTH {
            if SwissNameDictionary::max_usable_capacity(c) == c {
                VectorU32Allocator::push_back(&raw mut capacities_allowing_full_utilization, c);
            }
            c = c.wrapping_mul(2);
        }
        {
            rt::temp!(t, function_117);
            function_117::construct::<TestAtFullCapacityClosure<RuntimeTestRunner>>(
                t.p(),
                TestAtFullCapacityClosure::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<RuntimeTestRunner>::with_initial_capacities(
                isolate,
                &raw const capacities_allowing_full_utilization,
                t.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn test_enumeration_order(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }

    #[inline]
    pub unsafe fn test_same_h2(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        let mut i: u32 = 0;
        {
            rt::temp!(t, function_117);
            function_117::construct::<TestSameH2Closure<RuntimeTestRunner>>(
                t.p(),
                TestSameH2Closure::<RuntimeTestRunner> { i: &raw mut i, _of: std::marker::PhantomData },
            );
            TestSequence::<RuntimeTestRunner>::with_all_interesting_initial_capacities(isolate, t.live());
        }
    }

    #[inline]
    pub unsafe fn test_re_add_same_key(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_117);
            function_117::construct::<TestReAddSameKeyClosure<RuntimeTestRunner>>(
                t.p(),
                TestReAddSameKeyClosure::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<RuntimeTestRunner>::with_initial_capacity(isolate, 4, t.live());
        }
    }

    #[inline]
    pub unsafe fn test_beyond_initial_group(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_117);
            function_117::construct::<TestBeyondInitialGroupClosure<RuntimeTestRunner>>(
                t.p(),
                TestBeyondInitialGroupClosure::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<RuntimeTestRunner>::with_initial_capacity(isolate, 128, t.live());
        }
    }

    #[inline]
    pub unsafe fn test_wrap_around(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }

    #[inline]
    pub unsafe fn test_rehash_inplace(isolate: *mut Isolate) {
        // This test may fully fill the table and hardly depends on the underlying
        // shape (e.g., meta table structure). Thus not testing overly large
        // capacities.
        rt::object!(
            capacities_to_test = VectorU32Allocator::construct_from_initializer_list(initializer_list::<u32> {
                __begin: &[4u32, 8, 16, 128, 1024] as *const [u32; 5] as *const u32,
                __size: 5
            })
        );
        if TestSequence::<RuntimeTestRunner>::is_runtime_test::<true>() {
            {
                rt::temp!(t, function_117);
                function_117::construct::<TestRehashInplaceClosure<RuntimeTestRunner>>(
                    t.p(),
                    TestRehashInplaceClosure::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData },
                );
                TestSequence::<RuntimeTestRunner>::with_initial_capacities(isolate, capacities_to_test, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn test_shrink(isolate: *mut Isolate) {
        if TestSequence::<RuntimeTestRunner>::is_runtime_test::<true>() {
            {
                rt::temp!(t, function_117);
                function_117::construct::<TestShrinkClosure<RuntimeTestRunner>>(
                    t.p(),
                    TestShrinkClosure::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData },
                );
                TestSequence::<RuntimeTestRunner>::with_initial_capacity(isolate, 32, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn test_shrink_to_initial(isolate: *mut Isolate) {
        // When shrinking, we never go below SwissNameDictionary::INITIAL_CAPACITY.
        if TestSequence::<RuntimeTestRunner>::is_runtime_test::<true>() {
            {
                rt::temp!(t, function_117);
                function_117::construct::<TestShrinkToInitialClosure<RuntimeTestRunner>>(
                    t.p(),
                    TestShrinkToInitialClosure::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData },
                );
                TestSequence::<RuntimeTestRunner>::with_initial_capacity(isolate, 8, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn test_shrink_on_delete(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        {
            rt::temp!(t, function_117);
            function_117::construct::<TestShrinkOnDeleteClosure<RuntimeTestRunner>>(
                t.p(),
                TestShrinkOnDeleteClosure::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<RuntimeTestRunner>::with_initial_capacity(isolate, 32, t.live());
        }
    }

    #[inline]
    pub unsafe fn test_copy(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocationClosure<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestAllocationClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: CheckCounts + VerifyHeap,
    {
        // The test runner does the allocation automatically.
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_2((*s).initial_capacity),
            optional::<u32>::from_v_i32(0),
            optional::<u32>::from_v_i32(0),
        );
        TestSequence::<TestRunner>::verify_heap(s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSimpleAddClosure<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestSimpleAddClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: CheckCounts + FindEntry + Add + VerifyHeap + GetData,
    {
        let key1 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let value1 = Factory::internalize_utf8_string(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        );
        let details1 = PropertyDetails::with_kind(PropertyKind::Data, DONT_DELETE, PropertyCellType::NoCell, 0);
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_i32(4),
            optional::<u32>::from_v_i32(0),
            optional::<u32>::from_v_i32(0),
        );
        TestSequence::<TestRunner>::check_key_absent(s, DirectHandle::<Name>::from_direct_handle(key1));
        TestSequence::<TestRunner>::add(
            s,
            DirectHandle::<Name>::from_direct_handle(key1),
            DirectHandle::<Object>::from_handle_string(value1),
            details1,
        );
        TestSequence::<TestRunner>::check_data_at_key(
            s,
            DirectHandle::<Name>::from_direct_handle(key1),
            *INDEX_UNKNOWN.p(),
            optional::<Handle<Object>>::from_v_6::<Handle<String>, String>(value1),
            optional::<PropertyDetails>::from_v_ref(details1),
        );
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_i32(4),
            optional::<u32>::from_v_i32(1),
            optional::<u32>::from_v_i32(0),
        );
        let key2 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(
            Isolate::factory((*s).isolate),
            AllocationType::Old,
        ));
        let value2 = handle::<TaggedSmi, Smi>(Smi::from_int(123), (*s).isolate);
        let details2 = PropertyDetails::with_kind(PropertyKind::Data, DONT_DELETE, PropertyCellType::NoCell, 0);
        TestSequence::<TestRunner>::check_key_absent(s, DirectHandle::<Name>::from_direct_handle_symbol(key2));
        TestSequence::<TestRunner>::add(
            s,
            DirectHandle::<Name>::from_direct_handle_symbol(key2),
            DirectHandle::<Object>::from_handle_smi(value2),
            details2,
        );
        TestSequence::<TestRunner>::check_data_at_key(
            s,
            DirectHandle::<Name>::from_direct_handle_symbol(key2),
            *INDEX_UNKNOWN.p(),
            optional::<Handle<Object>>::from_v_6::<Handle<Smi>, Smi>(value2),
            optional::<PropertyDetails>::from_v_ref(details2),
        );
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_i32(4),
            optional::<u32>::from_v_i32(2),
            optional::<u32>::from_v_i32(0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSimpleUpdateClosure<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestSimpleUpdateClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: Add + VerifyHeap + FindEntry + Put + GetData + CheckCounts,
    {
        let key1 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let value1 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let details1 = PropertyDetails::with_kind(PropertyKind::Data, DONT_DELETE, PropertyCellType::NoCell, 0);
        TestSequence::<TestRunner>::add(
            s,
            DirectHandle::<Name>::from_direct_handle(key1),
            DirectHandle::<Object>::from_direct_handle(value1),
            details1,
        );
        let key2 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(
            Isolate::factory((*s).isolate),
            AllocationType::Old,
        ));
        let value2 = handle::<TaggedSmi, Smi>(Smi::from_int(123), (*s).isolate);
        let details2 = PropertyDetails::with_kind(PropertyKind::Data, DONT_DELETE, PropertyCellType::NoCell, 0);
        TestSequence::<TestRunner>::add(
            s,
            DirectHandle::<Name>::from_direct_handle_symbol(key2),
            DirectHandle::<Object>::from_handle_smi(value2),
            details2,
        );
        // Until here same operations as in Test "Add".

        let value1_updated = handle::<TaggedSmi, Smi>(Smi::from_int(456), (*s).isolate);
        let value2_updated = Factory::internalize_utf8_string(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"updated".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        );
        let details1_updated = details2;
        let details2_updated = details1;
        TestSequence::<TestRunner>::update_by_key(
            s,
            DirectHandle::<Name>::from_direct_handle(key1),
            DirectHandle::<Object>::from_handle_smi(value1_updated),
            details1_updated,
        );
        TestSequence::<TestRunner>::check_data_at_key(
            s,
            DirectHandle::<Name>::from_direct_handle(key1),
            *INDEX_UNKNOWN.p(),
            optional::<Handle<Object>>::from_v_6::<Handle<Smi>, Smi>(value1_updated),
            optional::<PropertyDetails>::from_v_ref(details1_updated),
        );
        TestSequence::<TestRunner>::check_data_at_key(
            s,
            DirectHandle::<Name>::from_direct_handle_symbol(key2),
            *INDEX_UNKNOWN.p(),
            optional::<Handle<Object>>::from_v_6::<Handle<Smi>, Smi>(value2),
            optional::<PropertyDetails>::from_v_ref(details2),
        );
        TestSequence::<TestRunner>::update_by_key(
            s,
            DirectHandle::<Name>::from_direct_handle_symbol(key2),
            DirectHandle::<Object>::from_handle_string(value2_updated),
            details2_updated,
        );
        TestSequence::<TestRunner>::check_data_at_key(
            s,
            DirectHandle::<Name>::from_direct_handle(key1),
            *INDEX_UNKNOWN.p(),
            optional::<Handle<Object>>::from_v_6::<Handle<Smi>, Smi>(value1_updated),
            optional::<PropertyDetails>::from_v_ref(details1_updated),
        );
        TestSequence::<TestRunner>::check_data_at_key(
            s,
            DirectHandle::<Name>::from_direct_handle_symbol(key2),
            *INDEX_UNKNOWN.p(),
            optional::<Handle<Object>>::from_v_6::<Handle<String>, String>(value2_updated),
            optional::<PropertyDetails>::from_v_ref(details2_updated),
        );
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_i32(4),
            optional::<u32>::from_v_i32(2),
            optional::<u32>::from_v_i32(0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSimpleDeleteClosure<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestSimpleDeleteClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: Add + VerifyHeap + FindEntry + Delete + GetData + CheckCounts,
    {
        let key1 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let value1 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let details1 = PropertyDetails::with_kind(PropertyKind::Data, DONT_DELETE, PropertyCellType::NoCell, 0);
        TestSequence::<TestRunner>::add(
            s,
            DirectHandle::<Name>::from_direct_handle(key1),
            DirectHandle::<Object>::from_direct_handle(value1),
            details1,
        );
        let key2 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(
            Isolate::factory((*s).isolate),
            AllocationType::Old,
        ));
        let value2 = handle::<TaggedSmi, Smi>(Smi::from_int(123), (*s).isolate);
        let details2 = PropertyDetails::with_kind(PropertyKind::Data, DONT_DELETE, PropertyCellType::NoCell, 0);
        TestSequence::<TestRunner>::add(
            s,
            DirectHandle::<Name>::from_direct_handle_symbol(key2),
            DirectHandle::<Object>::from_handle_smi(value2),
            details2,
        );
        // Until here same operations as in Test "Add".

        TestSequence::<TestRunner>::delete_by_key(s, DirectHandle::<Name>::from_direct_handle(key1));
        TestSequence::<TestRunner>::check_key_absent(s, DirectHandle::<Name>::from_direct_handle(key1));
        TestSequence::<TestRunner>::check_data_at_key(
            s,
            DirectHandle::<Name>::from_direct_handle_symbol(key2),
            *INDEX_UNKNOWN.p(),
            optional::<Handle<Object>>::from_v_6::<Handle<Smi>, Smi>(value2),
            optional::<PropertyDetails>::from_v_ref(details2),
        );
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_i32(4),
            optional::<u32>::from_v_i32(1),
            optional::<u32>::from_v_i32(1),
        );
        TestSequence::<TestRunner>::delete_by_key(s, DirectHandle::<Name>::from_direct_handle_symbol(key2));
        TestSequence::<TestRunner>::check_key_absent(s, DirectHandle::<Name>::from_direct_handle(key1));
        TestSequence::<TestRunner>::check_key_absent(s, DirectHandle::<Name>::from_direct_handle_symbol(key2));
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_i32(4),
            optional::<u32>::from_v_i32(0),
            optional::<u32>::from_v_i32(0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAddAtBoundariesClosure<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestAddAtBoundariesClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: CheckCounts + Add + VerifyHeap + FindEntry + GetData,
    {
        SharedSwissTableTests::<TestRunner>::add_at_boundaries(s);
        let capacity = (*s).initial_capacity;
        let mut boundary_indices = rt::room!(VectorU32Allocator);
        TestSequence::<TestRunner>::boundary_indices(&raw mut boundary_indices, capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let size = VectorU32Allocator::size(&raw const boundary_indices) as u32;
        let mut count: i32 = 0;
        for index in rt::values(
            VectorU32Allocator::begin(&raw mut boundary_indices).__i,
            VectorU32Allocator::end(&raw mut boundary_indices).__i,
        ) {
            let mut key = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut key, c"k".as_ptr(), {
                    to_string_u32(t.p(), index);
                    t.live()
                });
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut value, c"v".as_ptr(), {
                    to_string_u32(t.p(), index);
                    t.live()
                });
            }
            let _value = rt::guard(&raw mut value);
            let details = SharedSwissTableTests::<TestRunner>::distinct_details(count, 0);
            count = count.wrapping_add(1);
            {
                rt::temp!(t, Key);
                rt::temp!(t_2, OptionalStringBasicString);
                let v = t.p();
                <basic_string<i8>>::construct_copy(&raw mut (*v).str_, &raw const key);
                (*v).h1_override = optional::<FakeH1>::from_v(FakeH1::new(index.wrapping_add(BIG_MODULUS)));
                (*v).h2_override = optional::<FakeH2>::new();
                TestSequence::<TestRunner>::check_data_at_key_key(
                    s,
                    t.live(),
                    optional::<InternalIndex>::from_v(InternalIndex::new(index as usize)),
                    {
                        OptionalStringBasicString::construct_from_v_ref(t_2.p(), &raw mut value);
                        t_2.live()
                    },
                    optional::<PropertyDetails>::from_v_ref(details),
                );
            }
        }
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_ref(capacity),
            optional::<u32>::from_v_ref(size),
            optional::<u32>::from_v_i32(0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestUpdateAtBoundariesClosure<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestUpdateAtBoundariesClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: CheckCounts + Add + VerifyHeap + FindEntry + Put + GetData,
    {
        SharedSwissTableTests::<TestRunner>::add_at_boundaries(s);
        let capacity = (*s).initial_capacity;
        let mut boundary_indices = rt::room!(VectorU32Allocator);
        TestSequence::<TestRunner>::boundary_indices(&raw mut boundary_indices, capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let size = VectorU32Allocator::size(&raw const boundary_indices) as i32;
        let mut count: i32 = 0;
        for index in rt::values(
            VectorU32Allocator::begin(&raw mut boundary_indices).__i,
            VectorU32Allocator::end(&raw mut boundary_indices).__i,
        ) {
            let mut key = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut key, c"k".as_ptr(), {
                    to_string_u32(t.p(), index);
                    t.live()
                });
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut value, c"newv".as_ptr(), {
                    to_string_u32(t.p(), index);
                    t.live()
                });
            }
            let _value = rt::guard(&raw mut value);
            // setting offset means getting other PropertyDetails than before
            let details = SharedSwissTableTests::<TestRunner>::distinct_details(count, size);
            count = count.wrapping_add(1);
            {
                rt::temp!(t, Key);
                rt::temp!(t_2, basic_string<i8>);
                let v = t.p();
                <basic_string<i8>>::construct_copy(&raw mut (*v).str_, &raw const key);
                (*v).h1_override = optional::<FakeH1>::from_v(FakeH1::new(index.wrapping_add(BIG_MODULUS)));
                (*v).h2_override = optional::<FakeH2>::new();
                TestSequence::<TestRunner>::update_by_key_key(
                    s,
                    t.live(),
                    {
                        <basic_string<i8>>::construct_copy(t_2.p(), &raw const value);
                        t_2.live()
                    },
                    details,
                );
            }
        }
        count = 0;
        for index in rt::values(
            VectorU32Allocator::begin(&raw mut boundary_indices).__i,
            VectorU32Allocator::end(&raw mut boundary_indices).__i,
        ) {
            let mut key = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut key, c"k".as_ptr(), {
                    to_string_u32(t.p(), index);
                    t.live()
                });
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut value, c"newv".as_ptr(), {
                    to_string_u32(t.p(), index);
                    t.live()
                });
            }
            let _value = rt::guard(&raw mut value);
            let details = SharedSwissTableTests::<TestRunner>::distinct_details(count, size);
            count = count.wrapping_add(1);
            {
                rt::temp!(t, Key);
                rt::temp!(t_2, OptionalStringBasicString);
                let v = t.p();
                <basic_string<i8>>::construct_copy(&raw mut (*v).str_, &raw const key);
                (*v).h1_override = optional::<FakeH1>::from_v(FakeH1::new(index.wrapping_add(BIG_MODULUS)));
                (*v).h2_override = optional::<FakeH2>::new();
                TestSequence::<TestRunner>::check_data_at_key_key(
                    s,
                    t.live(),
                    optional::<InternalIndex>::from_v(InternalIndex::new(index as usize)),
                    {
                        OptionalStringBasicString::construct_from_v_ref(t_2.p(), &raw mut value);
                        t_2.live()
                    },
                    optional::<PropertyDetails>::from_v_ref(details),
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestDeleteAtBoundariesClosure<TestRunner> {
    pub i: *mut u32,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestDeleteAtBoundariesClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: CheckCounts + Add + VerifyHeap + FindEntry + Delete,
    {
        let mut boundary_indices = rt::room!(VectorU32Allocator);
        TestSequence::<TestRunner>::boundary_indices(&raw mut boundary_indices, (*s).initial_capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let number_of_entries = VectorU32Allocator::size(&raw const boundary_indices) as u32;
        if *(*this).i >= number_of_entries {
            // Nothing to do.
            return;
        }
        SharedSwissTableTests::<TestRunner>::add_at_boundaries(s);
        let entry_to_delete = *VectorU32Allocator::index(&raw mut boundary_indices, *(*this).i as usize);
        let h1 = entry_to_delete.wrapping_add(BIG_MODULUS);
        // We know that the key in question was added at bucket
        // |entry_to_delete| by add_at_boundaries.
        let mut key = rt::room!(Key);
        {
            rt::temp!(t, basic_string<i8>);
            add_str_move(&raw mut key.str_, c"k".as_ptr(), {
                to_string_u32(t.p(), entry_to_delete);
                t.live()
            });
            key.h1_override = optional::<FakeH1>::from_v(FakeH1::new(h1));
            key.h2_override = optional::<FakeH2>::new();
        }
        let _key = rt::guard(&raw mut key);
        TestSequence::<TestRunner>::delete_by_key_key(s, &raw const key);
        TestSequence::<TestRunner>::check_key_absent_key(s, &raw const key);
        // Account for the fact that a shrink-on-delete may have happened.
        let expected_capacity: u32 = if number_of_entries - 1 < (*s).initial_capacity / 4 {
            (*s).initial_capacity / 2
        } else {
            (*s).initial_capacity
        };
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_ref(expected_capacity),
            optional::<u32>::from_v(number_of_entries - 1),
            optional::<u32>::new_2(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOverwritePresentAtBoundariesClosure<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestOverwritePresentAtBoundariesClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: CheckCounts + Add + VerifyHeap + FindEntry + GetData,
    {
        SharedSwissTableTests::<TestRunner>::add_at_boundaries(s);
        let capacity = (*s).initial_capacity;
        let mut boundary_indices = rt::room!(VectorU32Allocator);
        TestSequence::<TestRunner>::boundary_indices(&raw mut boundary_indices, capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        rt::scoped!(VectorStringAllocator, keys = VectorStringAllocator::new());
        rt::scoped!(VectorStringAllocator, values = VectorStringAllocator::new());
        rt::scoped!(VectorPropertyDetails, details = VectorPropertyDetails::new());
        let mut count: i32 = 0;
        for index in rt::values(
            VectorU32Allocator::begin(&raw mut boundary_indices).__i,
            VectorU32Allocator::end(&raw mut boundary_indices).__i,
        ) {
            let mut key = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut key, c"additional_k".as_ptr(), {
                    to_string_u32(t.p(), index);
                    t.live()
                });
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut value, c"additional_v".as_ptr(), {
                    to_string_u32(t.p(), index);
                    t.live()
                });
            }
            let _value = rt::guard(&raw mut value);
            let d = SharedSwissTableTests::<TestRunner>::distinct_details(count, 0);
            count = count.wrapping_add(1);
            VectorStringAllocator::push_back_string_basic_string_2(&raw mut keys, &raw const key);
            VectorStringAllocator::push_back_string_basic_string_2(&raw mut values, &raw const value);
            VectorPropertyDetails::push_back(&raw mut details, d);
            {
                rt::temp!(t, Key);
                rt::temp!(t_2, OptionalStringBasicString);
                let v = t.p();
                <basic_string<i8>>::construct_copy(&raw mut (*v).str_, &raw const key);
                (*v).h1_override = optional::<FakeH1>::from_v(FakeH1::new(index.wrapping_add(BIG_MODULUS)));
                (*v).h2_override = optional::<FakeH2>::new();
                TestSequence::<TestRunner>::add_key(
                    s,
                    t.live(),
                    {
                        OptionalStringBasicString::construct_from_v_ref(t_2.p(), &raw mut value);
                        t_2.live()
                    },
                    optional::<PropertyDetails>::from_v_ref(d),
                );
            }
        }
        count = 0;
        for entry in rt::values(
            VectorU32Allocator::begin(&raw mut boundary_indices).__i,
            VectorU32Allocator::end(&raw mut boundary_indices).__i,
        ) {
            rt::object!(
                basic_string<i8>,
                key = <basic_string<i8>>::construct_copy(VectorStringAllocator::index(&raw mut keys, count as usize))
            );
            rt::object!(
                basic_string<i8>,
                value =
                    <basic_string<i8>>::construct_copy(VectorStringAllocator::index(&raw mut values, count as usize))
            );
            let d = *VectorPropertyDetails::index(&raw mut details, count as usize);
            // We don't know the indices where the new entries will land.
            {
                rt::temp!(t, Key);
                rt::temp!(t_2, OptionalStringBasicString);
                let v = t.p();
                <basic_string<i8>>::construct_copy(&raw mut (*v).str_, key);
                (*v).h1_override = optional::<FakeH1>::from_v(FakeH1::new(entry.wrapping_add(BIG_MODULUS)));
                (*v).h2_override = optional::<FakeH2>::new();
                TestSequence::<TestRunner>::check_data_at_key_key(
                    s,
                    t.live(),
                    optional::<InternalIndex>::new(),
                    {
                        OptionalStringBasicString::construct_from_v_ref(t_2.p(), value);
                        t_2.live()
                    },
                    optional::<PropertyDetails>::from_v_ref(d),
                );
            }
            count = count.wrapping_add(1);
        }
        // The entries added by add_at_boundaries must also still be there, at their
        // original indices.
        count = 0;
        for index in rt::values(
            VectorU32Allocator::begin(&raw mut boundary_indices).__i,
            VectorU32Allocator::end(&raw mut boundary_indices).__i,
        ) {
            let mut key = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut key, c"k".as_ptr(), {
                    to_string_u32(t.p(), index);
                    t.live()
                });
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut value, c"v".as_ptr(), {
                    to_string_u32(t.p(), index);
                    t.live()
                });
            }
            let _value = rt::guard(&raw mut value);
            let detail = *VectorPropertyDetails::at_const(DISTINCT_PROPERTY_DETAILS.p(), count as usize);
            count = count.wrapping_add(1);
            {
                rt::temp!(t, Key);
                rt::temp!(t_2, OptionalStringBasicString);
                let v = t.p();
                <basic_string<i8>>::construct_copy(&raw mut (*v).str_, &raw const key);
                (*v).h1_override = optional::<FakeH1>::from_v(FakeH1::new(index.wrapping_add(BIG_MODULUS)));
                (*v).h2_override = optional::<FakeH2>::new();
                TestSequence::<TestRunner>::check_data_at_key_key(
                    s,
                    t.live(),
                    optional::<InternalIndex>::from_v(InternalIndex::new(index as usize)),
                    {
                        OptionalStringBasicString::construct_from_v_ref(t_2.p(), &raw mut value);
                        t_2.live()
                    },
                    optional::<PropertyDetails>::from_v_ref(detail),
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTestsTestEmptyClosure<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> SharedSwissTableTestsTestEmptyClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: FindEntry,
    {
        // FindEntry on empty table succeeds.
        {
            rt::temp!(t, Key);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(
                &raw mut (*v).str_,
                c"some non-existing key".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            (*v).h1_override = optional::<FakeH1>::new();
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::check_key_absent_key(s, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTestsTestEmptyClosure_2<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> SharedSwissTableTestsTestEmptyClosure_2<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: Add + VerifyHeap + FindEntry + GetData + CheckCounts,
    {
        let d = PropertyDetails::empty(PropertyCellType::NoCell);
        // Adding to empty table causes resize.
        {
            rt::temp!(t, Key);
            rt::temp!(t_2, OptionalStringBasicString);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"some key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v).h1_override = optional::<FakeH1>::new();
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::add_key(
                s,
                t.live(),
                {
                    OptionalStringBasicString::construct_from_v_i8_array::<11>(t_2.p(), rt::literal(b"some value\0"));
                    t_2.live()
                },
                optional::<PropertyDetails>::from_v_ref(d),
            );
        }
        {
            rt::temp!(t, Key);
            rt::temp!(t_2, OptionalStringBasicString);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"some key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v).h1_override = optional::<FakeH1>::new();
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::check_data_at_key_key(
                s,
                t.live(),
                *INDEX_UNKNOWN.p(),
                {
                    OptionalStringBasicString::construct_from_v_i8_array::<11>(t_2.p(), rt::literal(b"some value\0"));
                    t_2.live()
                },
                optional::<PropertyDetails>::from_v_ref(d),
            );
        }
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_2(SwissNameDictionary::INITIAL_CAPACITY),
            optional::<u32>::from_v_i32(1),
            optional::<u32>::from_v_i32(0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTestsTestEmptyClosure_3<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> SharedSwissTableTestsTestEmptyClosure_3<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: CheckEnumerationOrder,
    {
        TestSequence::<TestRunner>::check_enumeration_order(s, &rt::scoped(VectorStringAllocator::new()).0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTestsTestEmptyClosure_4<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> SharedSwissTableTestsTestEmptyClosure_4<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: RehashInplace + CheckCounts + VerifyHeap,
    {
        TestSequence::<TestRunner>::rehash_inplace(s);
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_i32(0),
            optional::<u32>::from_v_i32(0),
            optional::<u32>::from_v_i32(0),
        );
        TestSequence::<TestRunner>::verify_heap(s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTestsTestEmptyClosure_5<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> SharedSwissTableTestsTestEmptyClosure_5<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: Shrink + CheckCounts + VerifyHeap,
    {
        TestSequence::<TestRunner>::shrink(s);
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_i32(0),
            optional::<u32>::from_v_i32(0),
            optional::<u32>::from_v_i32(0),
        );
        TestSequence::<TestRunner>::verify_heap(s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResize1Closure<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestResize1Closure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: Add + VerifyHeap + FindEntry + Delete + CheckCounts + GetData,
    {
        // Should be at least 8 so that we capture the transition from 8 bit to 16
        // bit meta table entries:
        let max_exponent: i32 = 9;
        // For all |exponent| between 0 and |max_exponent|, we add 2^|exponent|
        // entries, and then delete every second one of those. Note that we do
        // this all on a single table, meaning that the entries from the previous
        // value of |exponent| are still present.
        let mut added: u32 = 0;
        let mut deleted: u32 = 0;
        let mut offset: i32 = 0;
        let mut exponent: i32 = 0;
        while exponent <= max_exponent {
            let count: i32 = 1i32.wrapping_shl(exponent as u32);
            for i in 0..count {
                let mut key = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str_move(&raw mut key, c"key".as_ptr(), {
                        to_string(t.p(), offset.wrapping_add(i));
                        t.live()
                    });
                }
                let _key = rt::guard(&raw mut key);
                let mut value = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str_move(&raw mut value, c"value".as_ptr(), {
                        to_string(t.p(), offset.wrapping_add(i));
                        t.live()
                    });
                }
                let _value = rt::guard(&raw mut value);
                {
                    rt::temp!(t, Key);
                    rt::temp!(t_2, OptionalStringBasicString);
                    let v = t.p();
                    <basic_string<i8>>::construct_copy(&raw mut (*v).str_, &raw const key);
                    (*v).h1_override = optional::<FakeH1>::new();
                    (*v).h2_override = optional::<FakeH2>::new();
                    TestSequence::<TestRunner>::add_key(
                        s,
                        t.live(),
                        {
                            OptionalStringBasicString::construct_from_v_ref(t_2.p(), &raw mut value);
                            t_2.live()
                        },
                        optional::<PropertyDetails>::from_v(SharedSwissTableTests::<TestRunner>::distinct_details(
                            i, offset,
                        )),
                    );
                }
                added = added.wrapping_add(1);
            }
            let mut i: i32 = 0;
            while i < count {
                'next: {
                    if offset.wrapping_add(i) == 0 {
                        break 'next;
                    }
                    let mut key = rt::room!(basic_string<i8>);
                    {
                        rt::temp!(t, basic_string<i8>);
                        add_str_move(&raw mut key, c"key".as_ptr(), {
                            to_string(t.p(), offset.wrapping_add(i));
                            t.live()
                        });
                    }
                    let _key = rt::guard(&raw mut key);
                    {
                        rt::temp!(t, Key);
                        let v = t.p();
                        <basic_string<i8>>::construct_copy(&raw mut (*v).str_, &raw const key);
                        (*v).h1_override = optional::<FakeH1>::new();
                        (*v).h2_override = optional::<FakeH2>::new();
                        TestSequence::<TestRunner>::delete_by_key_key(s, t.live());
                    }
                    deleted = deleted.wrapping_add(1);
                }
                i = i.wrapping_add(2);
            }
            TestSequence::<TestRunner>::check_counts(
                s,
                *NO_UINT32.p(),
                optional::<u32>::from_v(added.wrapping_sub(deleted)),
                *NO_UINT32.p(),
            );
            offset = offset.wrapping_add(count);
            exponent += 1;
        }
        // Some internal consistency checks on the test itself:
        // Check that those entries that we expect are indeed present.
        let mut i: i32 = 0;
        while i < offset {
            {
                let mut key = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str_move(&raw mut key, c"key".as_ptr(), {
                        to_string(t.p(), i);
                        t.live()
                    });
                }
                let _key = rt::guard(&raw mut key);
                let mut value = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str_move(&raw mut value, c"value".as_ptr(), {
                        to_string(t.p(), i);
                        t.live()
                    });
                }
                let _value = rt::guard(&raw mut value);
                {
                    rt::temp!(t, Key);
                    rt::temp!(t_2, OptionalStringBasicString);
                    let v = t.p();
                    <basic_string<i8>>::construct_copy(&raw mut (*v).str_, &raw const key);
                    (*v).h1_override = optional::<FakeH1>::new();
                    (*v).h2_override = optional::<FakeH2>::new();
                    TestSequence::<TestRunner>::check_data_at_key_key(
                        s,
                        t.live(),
                        *INDEX_UNKNOWN.p(),
                        {
                            OptionalStringBasicString::construct_from_v_ref(t_2.p(), &raw mut value);
                            t_2.live()
                        },
                        optional::<PropertyDetails>::from_v(SharedSwissTableTests::<TestRunner>::distinct_details(
                            i, 0,
                        )),
                    );
                }
            }
            i = i.wrapping_add(2);
        }
        TestSequence::<TestRunner>::verify_heap(s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResize2Closure<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestResize2Closure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: Add + VerifyHeap + CheckCounts,
    {
        let count = SwissNameDictionary::max_usable_capacity((*s).initial_capacity);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"resize2".as_ptr(), rt::zeroed!(allocator<i8>));
            SharedSwissTableTests::<TestRunner>::add_multiple(s, count, t.live(), {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        // No resize:
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_2((*s).initial_capacity),
            optional::<u32>::from_v_ref(count),
            optional::<u32>::from_v_i32(0),
        );
        {
            rt::temp!(t, Key);
            rt::temp!(t_2, OptionalStringBasicString);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(
                &raw mut (*v).str_,
                c"key causing resize".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            (*v).h1_override = optional::<FakeH1>::new();
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::add_key(
                s,
                t.live(),
                {
                    OptionalStringBasicString::construct_copy_optional(t_2.p(), NO_VALUE.p());
                    t_2.live()
                },
                *NO_DETAILS.p(),
            );
        }
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v(2u32.wrapping_mul((*s).initial_capacity)),
            optional::<u32>::from_v(count.wrapping_add(1)),
            optional::<u32>::from_v_i32(0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAtFullCapacityClosure<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestAtFullCapacityClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: Add + VerifyHeap + CheckCounts + FindEntry + GetData + CheckEnumerationOrder,
    {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            SharedSwissTableTests::<TestRunner>::add_multiple(
                s,
                (*s).initial_capacity,
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"k_full_capacity".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"v_full_capacity".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
            );
        }
        // No resize must have happened.
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_2((*s).initial_capacity),
            optional::<u32>::from_v_2((*s).initial_capacity),
            optional::<u32>::from_v_i32(0),
        );
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            SharedSwissTableTests::<TestRunner>::check_multiple(
                s,
                (*s).initial_capacity,
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"k_full_capacity".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"v_full_capacity".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
                0,
            );
        }
        // Must make sure that the first |SwissNameDictionary::GROUP_WIDTH|
        // entries of the ctrl table contain a kEmpty, so that an unsuccessful
        // search stop, instead of going into an infinite loop. Therefore,
        // search for a fake key whose H1 is 0, making us start from ctrl
        // table bucket 0.
        {
            rt::temp!(t, Key);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(
                &raw mut (*v).str_,
                c"non_existing_key".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            (*v).h1_override = optional::<FakeH1>::from_v(FakeH1::new(0));
            (*v).h2_override = optional::<FakeH2>::from_v(FakeH2 { value: 1 });
            TestSequence::<TestRunner>::check_key_absent_key(s, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSameH2Closure<TestRunner> {
    pub i: *mut u32,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestSameH2Closure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: Add + VerifyHeap + FindEntry + GetData + Delete,
    {
        // Let's try a few different values for h1, starting at big_modulus;.
        let first_h1 = (*(*this).i).wrapping_mul(13).wrapping_add(BIG_MODULUS);
        let second_h1 = first_h1.wrapping_add((*s).initial_capacity);
        let first_entry: u32 = rt::rem(first_h1, (*s).initial_capacity);
        let second_entry: u32 = rt::rem(first_h1.wrapping_add(1), (*s).initial_capacity);
        // Add two keys with same H1 modulo capacity and same H2.
        let mut _1 = rt::room!(Key);
        <basic_string<i8>>::construct_with_s(&raw mut _1.str_, c"first_key".as_ptr(), rt::zeroed!(allocator<i8>));
        _1.h1_override = optional::<FakeH1>::from_v(FakeH1::new(first_h1));
        _1.h2_override = optional::<FakeH2>::from_v(FakeH2 { value: 42 });
        let _k1 = rt::guard(&raw mut _1);
        let mut _2 = rt::room!(Key);
        <basic_string<i8>>::construct_with_s(&raw mut _2.str_, c"second_key".as_ptr(), rt::zeroed!(allocator<i8>));
        _2.h1_override = optional::<FakeH1>::from_v(FakeH1::new(second_h1));
        _2.h2_override = optional::<FakeH2>::from_v(FakeH2 { value: 42 });
        let _k2 = rt::guard(&raw mut _2);
        {
            rt::temp!(t, OptionalStringBasicString);
            OptionalStringBasicString::construct_from_v_i8_array::<3>(t.p(), rt::literal(b"v1\0"));
            TestSequence::<TestRunner>::add_key(s, &raw const _1, t.live(), *NO_DETAILS.p());
        }
        {
            rt::temp!(t, OptionalStringBasicString);
            OptionalStringBasicString::construct_from_v_i8_array::<3>(t.p(), rt::literal(b"v2\0"));
            TestSequence::<TestRunner>::add_key(s, &raw const _2, t.live(), *NO_DETAILS.p());
        }
        {
            rt::temp!(t, OptionalStringBasicString);
            TestSequence::<TestRunner>::check_data_at_key_key(
                s,
                &raw const _1,
                optional::<InternalIndex>::from_v(InternalIndex::new(first_entry as usize)),
                {
                    OptionalStringBasicString::construct_from_v_i8_array::<3>(t.p(), rt::literal(b"v1\0"));
                    t.live()
                },
                *NO_DETAILS.p(),
            );
        }
        {
            rt::temp!(t, OptionalStringBasicString);
            TestSequence::<TestRunner>::check_data_at_key_key(
                s,
                &raw const _2,
                optional::<InternalIndex>::from_v(InternalIndex::new(second_entry as usize)),
                {
                    OptionalStringBasicString::construct_from_v_i8_array::<3>(t.p(), rt::literal(b"v2\0"));
                    t.live()
                },
                *NO_DETAILS.p(),
            );
        }
        // Deletion works, too.
        TestSequence::<TestRunner>::delete_by_key_key(s, &raw const _2);
        TestSequence::<TestRunner>::check_has_key(s, &raw const _1);
        TestSequence::<TestRunner>::check_key_absent_key(s, &raw const _2);
        *(*this).i = (*(*this).i).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestReAddSameKeyClosure<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestReAddSameKeyClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: Add + VerifyHeap + FindEntry + Delete + GetData + CheckEnumerationOrder,
    {
        {
            rt::temp!(t, Key);
            rt::temp!(t_2, OptionalStringBasicString);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"some_key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v).h1_override = optional::<FakeH1>::new();
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::add_key(
                s,
                t.live(),
                {
                    OptionalStringBasicString::construct_from_v_i8_array::<11>(t_2.p(), rt::literal(b"some_value\0"));
                    t_2.live()
                },
                optional::<PropertyDetails>::from_v(SharedSwissTableTests::<TestRunner>::distinct_details(0, 0)),
            );
        }
        {
            rt::temp!(t, Key);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"some_key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v).h1_override = optional::<FakeH1>::new();
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::delete_by_key_key(s, t.live());
        }
        {
            rt::temp!(t, Key);
            rt::temp!(t_2, OptionalStringBasicString);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"some_key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v).h1_override = optional::<FakeH1>::new();
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::add_key(
                s,
                t.live(),
                {
                    OptionalStringBasicString::construct_from_v_i8_array::<10>(t_2.p(), rt::literal(b"new_value\0"));
                    t_2.live()
                },
                optional::<PropertyDetails>::from_v(SharedSwissTableTests::<TestRunner>::distinct_details(1, 0)),
            );
        }
        {
            rt::temp!(t, Key);
            rt::temp!(t_2, OptionalStringBasicString);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"some_key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v).h1_override = optional::<FakeH1>::new();
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::check_data_at_key_key(
                s,
                t.live(),
                *INDEX_UNKNOWN.p(),
                {
                    OptionalStringBasicString::construct_from_v_i8_array::<10>(t_2.p(), rt::literal(b"new_value\0"));
                    t_2.live()
                },
                optional::<PropertyDetails>::from_v(SharedSwissTableTests::<TestRunner>::distinct_details(1, 0)),
            );
        }
        {
            rt::temp!(t, [basic_string<i8>; 1]);
            rt::temp!(t_2, VectorStringAllocator);
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                t_2.p(),
                initializer_list::<basic_string<i8>> {
                    __begin: {
                        <basic_string<i8>>::construct_with_s(
                            t.p() as *mut basic_string<i8>,
                            c"some_key".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    } as *const basic_string<i8>,
                    __size: 1,
                },
            );
            TestSequence::<TestRunner>::check_enumeration_order(s, t_2.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBeyondInitialGroupClosure<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestBeyondInitialGroupClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: Add + VerifyHeap + FindEntry + GetData + Delete,
    {
        let h1: u32 = 33; // Arbitrarily chosen.
        let count: u32 = 37; // Will lead to more than 2 groups being filled.
        for i in 0..count {
            let mut key = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut key, c"key".as_ptr(), {
                    to_string_u32(t.p(), i);
                    t.live()
                });
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut value, c"value".as_ptr(), {
                    to_string_u32(t.p(), i);
                    t.live()
                });
            }
            let _value = rt::guard(&raw mut value);
            {
                rt::temp!(t, Key);
                rt::temp!(t_2, OptionalStringBasicString);
                let v = t.p();
                <basic_string<i8>>::construct_copy(&raw mut (*v).str_, &raw const key);
                (*v).h1_override = optional::<FakeH1>::from_v(FakeH1::new(h1));
                (*v).h2_override = optional::<FakeH2>::new();
                TestSequence::<TestRunner>::add_key(
                    s,
                    t.live(),
                    {
                        OptionalStringBasicString::construct_from_v_ref(t_2.p(), &raw mut value);
                        t_2.live()
                    },
                    *NO_DETAILS.p(),
                );
            }
        }
        {
            rt::temp!(t, Key);
            rt::temp!(t_2, OptionalStringBasicString);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"key36".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v).h1_override = optional::<FakeH1>::from_v(FakeH1::new(h1));
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::check_data_at_key_key(
                s,
                t.live(),
                *INDEX_UNKNOWN.p(),
                {
                    OptionalStringBasicString::construct_from_v_i8_array::<8>(t_2.p(), rt::literal(b"value36\0"));
                    t_2.live()
                },
                *NO_DETAILS.p(),
            );
        }
        // Deleting something shouldn't disturb further additions.
        {
            rt::temp!(t, Key);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"key14".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v).h1_override = optional::<FakeH1>::from_v(FakeH1::new(h1));
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::delete_by_key_key(s, t.live());
        }
        {
            rt::temp!(t, Key);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"key15".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v).h1_override = optional::<FakeH1>::from_v(FakeH1::new(h1));
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::delete_by_key_key(s, t.live());
        }
        {
            rt::temp!(t, Key);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"key16".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v).h1_override = optional::<FakeH1>::from_v(FakeH1::new(h1));
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::delete_by_key_key(s, t.live());
        }
        {
            rt::temp!(t, Key);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"key17".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v).h1_override = optional::<FakeH1>::from_v(FakeH1::new(h1));
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::delete_by_key_key(s, t.live());
        }
        {
            rt::temp!(t, Key);
            rt::temp!(t_2, OptionalStringBasicString);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"key37".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v).h1_override = optional::<FakeH1>::from_v(FakeH1::new(h1));
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::add_key(
                s,
                t.live(),
                {
                    OptionalStringBasicString::construct_from_v_i8_array::<8>(t_2.p(), rt::literal(b"value37\0"));
                    t_2.live()
                },
                *NO_DETAILS.p(),
            );
        }
        {
            rt::temp!(t, Key);
            rt::temp!(t_2, OptionalStringBasicString);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"key37".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v).h1_override = optional::<FakeH1>::from_v(FakeH1::new(h1));
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::check_data_at_key_key(
                s,
                t.live(),
                *INDEX_UNKNOWN.p(),
                {
                    OptionalStringBasicString::construct_from_v_i8_array::<8>(t_2.p(), rt::literal(b"value37\0"));
                    t_2.live()
                },
                *NO_DETAILS.p(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRehashInplaceClosure<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestRehashInplaceClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner:
            Add + VerifyHeap + FindEntry + Delete + CheckCounts + RehashInplace + GetData + CheckEnumerationOrder,
    {
        if (*s).initial_capacity <= 8 {
            // Add 3 elements, which will not cause a resize. Then delete the
            // first key before rehasing.

            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"key".as_ptr(), rt::zeroed!(allocator<i8>));
                SharedSwissTableTests::<TestRunner>::add_multiple(s, 3, t.live(), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                });
            }
            {
                rt::temp!(t, Key);
                let v = t.p();
                <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"key0".as_ptr(), rt::zeroed!(allocator<i8>));
                (*v).h1_override = optional::<FakeH1>::new();
                (*v).h2_override = optional::<FakeH2>::new();
                TestSequence::<TestRunner>::delete_by_key_key(s, t.live());
            }
            // We shouldn't have done a resize on deletion or addition:
            TestSequence::<TestRunner>::check_counts(
                s,
                optional::<u32>::from_v_2((*s).initial_capacity),
                optional::<u32>::from_v_i32(2),
                optional::<u32>::from_v_i32(1),
            );
            TestSequence::<TestRunner>::rehash_inplace(s);
            {
                rt::temp!(t, Key);
                rt::temp!(t_2, OptionalStringBasicString);
                let v = t.p();
                <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"key1".as_ptr(), rt::zeroed!(allocator<i8>));
                (*v).h1_override = optional::<FakeH1>::new();
                (*v).h2_override = optional::<FakeH2>::new();
                TestSequence::<TestRunner>::check_data_at_key_key(
                    s,
                    t.live(),
                    *INDEX_UNKNOWN.p(),
                    {
                        OptionalStringBasicString::construct_from_v_i8_array::<7>(t_2.p(), rt::literal(b"value1\0"));
                        t_2.live()
                    },
                    *NO_DETAILS.p(),
                );
            }
            {
                rt::temp!(t, Key);
                rt::temp!(t_2, OptionalStringBasicString);
                let v = t.p();
                <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"key2".as_ptr(), rt::zeroed!(allocator<i8>));
                (*v).h1_override = optional::<FakeH1>::new();
                (*v).h2_override = optional::<FakeH2>::new();
                TestSequence::<TestRunner>::check_data_at_key_key(
                    s,
                    t.live(),
                    *INDEX_UNKNOWN.p(),
                    {
                        OptionalStringBasicString::construct_from_v_i8_array::<7>(t_2.p(), rt::literal(b"value2\0"));
                        t_2.live()
                    },
                    *NO_DETAILS.p(),
                );
            }
            {
                rt::temp!(t, [basic_string<i8>; 2]);
                rt::temp!(t_2, VectorStringAllocator);
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    t_2.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a = t.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(a, c"key1".as_ptr(), rt::zeroed!(allocator<i8>));
                            <basic_string<i8>>::construct_with_s(
                                a.add(1),
                                c"key2".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
                TestSequence::<TestRunner>::check_enumeration_order(s, t_2.live());
            }
        } else {
            let count = SwissNameDictionary::max_usable_capacity((*s).initial_capacity).wrapping_sub(5);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"key".as_ptr(), rt::zeroed!(allocator<i8>));
                SharedSwissTableTests::<TestRunner>::add_multiple(s, count, t.live(), {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                });
            }
            {
                rt::temp!(t, Key);
                let v = t.p();
                <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"key1".as_ptr(), rt::zeroed!(allocator<i8>));
                (*v).h1_override = optional::<FakeH1>::new();
                (*v).h2_override = optional::<FakeH2>::new();
                TestSequence::<TestRunner>::delete_by_key_key(s, t.live());
            }
            {
                rt::temp!(t, Key);
                let v = t.p();
                <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"key2".as_ptr(), rt::zeroed!(allocator<i8>));
                (*v).h1_override = optional::<FakeH1>::new();
                (*v).h2_override = optional::<FakeH2>::new();
                TestSequence::<TestRunner>::delete_by_key_key(s, t.live());
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, Key);
                let v = t_2.p();
                add_str_move(&raw mut (*v).str_, c"key".as_ptr(), {
                    to_string_u32(t.p(), count.wrapping_sub(1));
                    t.live()
                });
                (*v).h1_override = optional::<FakeH1>::new();
                (*v).h2_override = optional::<FakeH2>::new();
                TestSequence::<TestRunner>::delete_by_key_key(s, t_2.live());
            }
            // We shouldn't have done a resize on deletion or addition:
            TestSequence::<TestRunner>::check_counts(
                s,
                optional::<u32>::from_v_2((*s).initial_capacity),
                optional::<u32>::from_v(count.wrapping_sub(3)),
                optional::<u32>::from_v_i32(3),
            );
            TestSequence::<TestRunner>::rehash_inplace(s);
            rt::scoped!(VectorStringAllocator, expected_enum_order = VectorStringAllocator::new());
            for i in 0..count {
                if i == 1 || i == 2 || i == count - 1 {
                    // These are the keys we deleted.
                    continue;
                }
                let mut key = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    add_str_move(&raw mut key, c"key".as_ptr(), {
                        to_string_u32(t.p(), i);
                        t.live()
                    });
                }
                let _key = rt::guard(&raw mut key);
                let d = *VectorPropertyDetails::index_const(
                    DISTINCT_PROPERTY_DETAILS.p(),
                    rt::rem(i as usize, VectorPropertyDetails::size(DISTINCT_PROPERTY_DETAILS.p())),
                );
                {
                    rt::temp!(t, Key);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, OptionalStringBasicString);
                    let v = t.p();
                    <basic_string<i8>>::construct_copy(&raw mut (*v).str_, &raw const key);
                    (*v).h1_override = optional::<FakeH1>::new();
                    (*v).h2_override = optional::<FakeH2>::new();
                    TestSequence::<TestRunner>::check_data_at_key_key(
                        s,
                        t.live(),
                        *INDEX_UNKNOWN.p(),
                        {
                            OptionalStringBasicString::construct_from_v(t_4.p(), {
                                add_str_move(t_3.p(), c"value".as_ptr(), {
                                    to_string_u32(t_2.p(), i);
                                    t_2.live()
                                });
                                t_3.live()
                            });
                            t_4.live()
                        },
                        optional::<PropertyDetails>::from_v_ref(d),
                    );
                }
                VectorStringAllocator::push_back_string_basic_string_2(&raw mut expected_enum_order, &raw const key);
            }
            TestSequence::<TestRunner>::check_enumeration_order(s, &raw const expected_enum_order);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestShrinkClosure<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestShrinkClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: Add + VerifyHeap + Shrink + FindEntry + GetData + CheckEnumerationOrder + CheckCounts,
    {
        // Filling less than a forth of the table:
        let count: u32 = 4;
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"key".as_ptr(), rt::zeroed!(allocator<i8>));
            SharedSwissTableTests::<TestRunner>::add_multiple(s, count, t.live(), {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        TestSequence::<TestRunner>::shrink(s);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"key".as_ptr(), rt::zeroed!(allocator<i8>));
            SharedSwissTableTests::<TestRunner>::check_multiple(
                s,
                count,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                0,
            );
        }
        // Shrink doesn't shrink to fit, but only halves the capacity.
        let expected_capacity = (*s).initial_capacity / 2;
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_ref(expected_capacity),
            optional::<u32>::from_v_i32(4),
            optional::<u32>::from_v_i32(0),
        );
        {
            rt::temp!(t, [basic_string<i8>; 4]);
            rt::temp!(t_2, VectorStringAllocator);
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                t_2.p(),
                initializer_list::<basic_string<i8>> {
                    __begin: {
                        let a = t.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::construct_with_s(a, c"key0".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::construct_with_s(a.add(1), c"key1".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::construct_with_s(a.add(2), c"key2".as_ptr(), rt::zeroed!(allocator<i8>));
                        <basic_string<i8>>::construct_with_s(a.add(3), c"key3".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    } as *const basic_string<i8>,
                    __size: 4,
                },
            );
            TestSequence::<TestRunner>::check_enumeration_order(s, t_2.live());
        }
        TestSequence::<TestRunner>::verify_heap(s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestShrinkToInitialClosure<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestShrinkToInitialClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: Shrink + CheckCounts,
    {
        TestSequence::<TestRunner>::shrink(s);
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_2(SwissNameDictionary::INITIAL_CAPACITY),
            optional::<u32>::from_v_i32(0),
            optional::<u32>::from_v_i32(0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestShrinkOnDeleteClosure<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestShrinkOnDeleteClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>)
    where
        TestRunner: Add + VerifyHeap + FindEntry + Delete + CheckCounts,
    {
        // Adds key0 ... key9:
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"key".as_ptr(), rt::zeroed!(allocator<i8>));
            SharedSwissTableTests::<TestRunner>::add_multiple(s, 10, t.live(), {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        // We remove some entries. Each time less than a forth of the table is
        // used by present entries, it's shrunk to half.

        {
            rt::temp!(t, Key);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"key9".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v).h1_override = optional::<FakeH1>::new();
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::delete_by_key_key(s, t.live());
        }
        {
            rt::temp!(t, Key);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"key8".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v).h1_override = optional::<FakeH1>::new();
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::delete_by_key_key(s, t.live());
        }
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_i32(32),
            optional::<u32>::from_v_i32(8),
            optional::<u32>::from_v_i32(2),
        );
        {
            rt::temp!(t, Key);
            let v = t.p();
            <basic_string<i8>>::construct_with_s(&raw mut (*v).str_, c"key7".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v).h1_override = optional::<FakeH1>::new();
            (*v).h2_override = optional::<FakeH2>::new();
            TestSequence::<TestRunner>::delete_by_key_key(s, t.live());
        }
        // Deleted count is 0 after rehash.
        TestSequence::<TestRunner>::check_counts(
            s,
            optional::<u32>::from_v_i32(16),
            optional::<u32>::from_v_i32(7),
            optional::<u32>::from_v_i32(0),
        );
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestAllocationClosure<TestRunner>
where
    TestRunner: CheckCounts + VerifyHeap,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestAllocationClosure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestSimpleAddClosure<TestRunner>
where
    TestRunner: CheckCounts + FindEntry + Add + VerifyHeap + GetData,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestSimpleAddClosure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestSimpleUpdateClosure<TestRunner>
where
    TestRunner: Add + VerifyHeap + FindEntry + Put + GetData + CheckCounts,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestSimpleUpdateClosure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestSimpleDeleteClosure<TestRunner>
where
    TestRunner: Add + VerifyHeap + FindEntry + Delete + GetData + CheckCounts,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestSimpleDeleteClosure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestAddAtBoundariesClosure<TestRunner>
where
    TestRunner: CheckCounts + Add + VerifyHeap + FindEntry + GetData,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestAddAtBoundariesClosure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestUpdateAtBoundariesClosure<TestRunner>
where
    TestRunner: CheckCounts + Add + VerifyHeap + FindEntry + Put + GetData,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestUpdateAtBoundariesClosure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestDeleteAtBoundariesClosure<TestRunner>
where
    TestRunner: CheckCounts + Add + VerifyHeap + FindEntry + Delete,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestDeleteAtBoundariesClosure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestOverwritePresentAtBoundariesClosure<TestRunner>
where
    TestRunner: CheckCounts + Add + VerifyHeap + FindEntry + GetData,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestOverwritePresentAtBoundariesClosure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for SharedSwissTableTestsTestEmptyClosure<TestRunner>
where
    TestRunner: FindEntry,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        SharedSwissTableTestsTestEmptyClosure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for SharedSwissTableTestsTestEmptyClosure_2<TestRunner>
where
    TestRunner: Add + VerifyHeap + FindEntry + GetData + CheckCounts,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        SharedSwissTableTestsTestEmptyClosure_2::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for SharedSwissTableTestsTestEmptyClosure_3<TestRunner>
where
    TestRunner: CheckEnumerationOrder,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        SharedSwissTableTestsTestEmptyClosure_3::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for SharedSwissTableTestsTestEmptyClosure_4<TestRunner>
where
    TestRunner: RehashInplace + CheckCounts + VerifyHeap,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        SharedSwissTableTestsTestEmptyClosure_4::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for SharedSwissTableTestsTestEmptyClosure_5<TestRunner>
where
    TestRunner: Shrink + CheckCounts + VerifyHeap,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        SharedSwissTableTestsTestEmptyClosure_5::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestResize1Closure<TestRunner>
where
    TestRunner: Add + VerifyHeap + FindEntry + Delete + CheckCounts + GetData,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestResize1Closure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestResize2Closure<TestRunner>
where
    TestRunner: Add + VerifyHeap + CheckCounts,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestResize2Closure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestAtFullCapacityClosure<TestRunner>
where
    TestRunner: Add + VerifyHeap + CheckCounts + FindEntry + GetData + CheckEnumerationOrder,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestAtFullCapacityClosure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestSameH2Closure<TestRunner>
where
    TestRunner: Add + VerifyHeap + FindEntry + GetData + Delete,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestSameH2Closure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestReAddSameKeyClosure<TestRunner>
where
    TestRunner: Add + VerifyHeap + FindEntry + Delete + GetData + CheckEnumerationOrder,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestReAddSameKeyClosure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestBeyondInitialGroupClosure<TestRunner>
where
    TestRunner: Add + VerifyHeap + FindEntry + GetData + Delete,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestBeyondInitialGroupClosure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestRehashInplaceClosure<TestRunner>
where
    TestRunner: Add + VerifyHeap + FindEntry + Delete + CheckCounts + RehashInplace + GetData + CheckEnumerationOrder,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestRehashInplaceClosure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestShrinkClosure<TestRunner>
where
    TestRunner: Add + VerifyHeap + Shrink + FindEntry + GetData + CheckEnumerationOrder + CheckCounts,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestShrinkClosure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestShrinkToInitialClosure<TestRunner>
where
    TestRunner: Shrink + CheckCounts,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestShrinkToInitialClosure::<TestRunner>::call(this, s)
    }
}

impl<TestRunner: Copy> Call<*mut TestSequence<TestRunner>, ()> for TestShrinkOnDeleteClosure<TestRunner>
where
    TestRunner: Add + VerifyHeap + FindEntry + Delete + CheckCounts,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut TestSequence<TestRunner>) {
        TestShrinkOnDeleteClosure::<TestRunner>::call(this, s)
    }
}
