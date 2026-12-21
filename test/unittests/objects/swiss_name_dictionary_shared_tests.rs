// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-name-dictionary-shared-tests.h

use std::marker::PhantomData;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::{FakeH1Opt, FakeH2Opt, OptionalStringBasicString, optional_2, optional_3};
use crate::lib::string::{add_str, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::common::globals::AllocationType;
use crate::src::copies::lib::string::add_copy_string;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::{DONT_DELETE, PropertyCellType, PropertyDetails, PropertyKind};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::test_::unittests::objects::swiss_name_dictionary_csa_unittest::CSATestRunner;
use crate::test_::unittests::objects::swiss_name_dictionary_infra::{
    Add, CheckDataAtKey, CheckKeyAbsent, DISTINCT_PROPERTY_DETAILS, DeleteByKey, FakeH1, FakeH2, INDEX_UNKNOWN, Key,
    NO_DETAILS, NO_UINT32, NO_VALUE, TestSequence, UpdateByKey,
};
use crate::test_::unittests::objects::swiss_name_dictionary_unittest::RuntimeTestRunner;
use crate::third_party::libc__::src::src::string::{to_string, to_string_u32};
use rt::{Place as _, Ptr, Text as _};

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
    pub _of: PhantomData<TestRunner>,
}

//
// Helpers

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
        let size = DISTINCT_PROPERTY_DETAILS.p().size() as i32;
        *DISTINCT_PROPERTY_DETAILS.p().index(rt::rem(index.wrapping_add(offset), size) as usize)
    }

    /// Adds elements at the boundaries of the table, e.g. to buckets 0, 1,
    /// capacity() - 2, and capacity() - 1. (But only three of those if the table
    /// can't hold 4 elements without resizing).
    #[inline]
    pub unsafe fn add_at_boundaries(s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: CheckCounts + Add,
    {
        let capacity = s.initial_capacity;
        rt::object!(vector<u32, allocator<u32>>, mut interesting_indices = TestSequence::<TestRunner>::boundary_indices(capacity));
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::from_value_2(capacity),
            optional_2::<u32>::from_value_i32(0),
            optional_2::<u32>::from_value_i32(0),
        );
        let mut count: i32 = 0;
        for index in rt::values(interesting_indices.begin_mut().__i, interesting_indices.end_mut().__i) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), index);
                add_str(key.p(), c"k".p(), t.live());
            }
            let _key = rt::guard(key.p());
            let mut value = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), index);
                add_str(value.p(), c"v".p(), t.live());
            }
            let _value = rt::guard(value.p());
            let details = Self::distinct_details(count, 0);
            count = count.wrapping_add(1);
            (*s).add_key(
                Ptr::to(
                    &mut rt::scoped(Key {
                        str_: string::new_copy(key.p()),
                        h1_override: FakeH1Opt::from_value(FakeH1::new(index.wrapping_add(BIG_MODULUS))),
                        h2_override: FakeH2Opt::new(),
                    })
                    .0,
                ),
                Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_value_3(value.p())).0),
                optional_3::from_value_2(details),
            );
        }
        // We didn't want to cause a resize:
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::from_value_2(capacity),
            optional_2::<u32>::new(),
            optional_2::<u32>::new(),
        );
    }

    /// Adds |count| entries to the table, using their unmodified hashes, of the
    /// form key_i -> (value_i, details_i), where key_i and value_i are build from
    /// appending the actual index (e.g., 0, ...., counts - 1) to |key_prefix| and
    /// |value_prefix|, respectively. The property details are taken from
    /// |distinct_property_details|.
    #[inline]
    pub unsafe fn add_multiple(
        s: Ptr<TestSequence<TestRunner>>,
        count: u32,
        key_prefix: Ptr<string>,
        value_prefix: Ptr<string>,
    ) where
        TestSequence<TestRunner>: Add,
    {
        for i in 0..count {
            let mut key = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), i);
                add_copy_string(key.p(), key_prefix, t.live());
            }
            let _key = rt::guard(key.p());
            let mut value = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), i);
                add_copy_string(value.p(), value_prefix, t.live());
            }
            let _value = rt::guard(value.p());
            let d = Self::distinct_details(i as i32, 0);
            (*s).add_key(
                Ptr::to(
                    &mut rt::scoped(Key {
                        str_: string::new_copy(key.p()),
                        h1_override: FakeH1Opt::new(),
                        h2_override: FakeH2Opt::new(),
                    })
                    .0,
                ),
                Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_value_3(value.p())).0),
                optional_3::from_value_2(d),
            );
        }
    }

    /// Checks that |count| entries exist, as they would have been added by a call
    /// to add_multiple with the same arguments.
    #[inline]
    pub unsafe fn check_multiple(
        s: Ptr<TestSequence<TestRunner>>,
        count: u32,
        key_prefix: Ptr<string>,
        value_prefix: Ptr<string>,
        details_offset: i32,
    ) where
        TestSequence<TestRunner>: CheckDataAtKey + CheckEnumerationOrder,
    {
        // DCHECK_LE(count, SwissNameDictionary::max_usable_capacity(s.initial_capacity));
        rt::scoped!(vector<string, allocator<string>>, expected_keys = vector::<string, allocator<string>>::new());
        for i in 0..count {
            let mut key = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), i);
                add_copy_string(key.p(), key_prefix, t.live());
            }
            let _key = rt::guard(key.p());
            expected_keys.push_back_copy_3(key.p());
            let mut value = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), i);
                add_copy_string(value.p(), value_prefix, t.live());
            }
            let _value = rt::guard(value.p());
            let details_index =
                rt::rem((details_offset as u32).wrapping_add(i) as usize, DISTINCT_PROPERTY_DETAILS.p().size()) as i32;
            let d = *DISTINCT_PROPERTY_DETAILS.p().index(details_index as usize);
            s.check_data_at_key_key(
                Ptr::to(
                    &mut rt::scoped(Key {
                        str_: string::new_copy(key.p()),
                        h1_override: FakeH1Opt::new(),
                        h2_override: FakeH2Opt::new(),
                    })
                    .0,
                ),
                *INDEX_UNKNOWN.p(),
                Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_value_3(value.p())).0),
                optional_3::from_value_2(d),
            );
        }
        <TestSequence<TestRunner> as CheckEnumerationOrder>::check_enumeration_order(&s, expected_keys.p());
    }
}

impl SharedSwissTableTests<CSATestRunner> {
    //
    // Start of actual tests.

    #[inline]
    pub unsafe fn test_allocation(isolate: Ptr<Isolate>) {
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                TestAllocationClosure<CSATestRunner>,
            >(TestAllocationClosure::<CSATestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_all_interesting_initial_capacities(isolate, t);
    }

    /// Simple test for adding entries. Also uses non-Symbol keys and non-String
    /// values, which is not supported by the higher-level testing infrastructure.
    #[inline]
    pub unsafe fn test_simple_add(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                TestSimpleAddClosure<CSATestRunner>,
            >(TestSimpleAddClosure::<CSATestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacity(isolate, 4, t);
    }

    /// Simple test for updating existing entries. Also uses non-Symbol keys and
    /// non-String values, which is not supported by the higher-level testing
    /// infrastructure.
    #[inline]
    pub unsafe fn test_simple_update(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                TestSimpleUpdateClosure<CSATestRunner>,
            >(TestSimpleUpdateClosure::<CSATestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacity(isolate, 4, t);
    }

    /// Simple test for deleting existing entries. Also uses non-Symbol keys and
    /// non-String values, which is not supported by the higher-level testing
    /// infrastructure.
    #[inline]
    pub unsafe fn test_simple_delete(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                TestSimpleDeleteClosure<CSATestRunner>,
            >(TestSimpleDeleteClosure::<CSATestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacity(isolate, 4, t);
    }

    /// Adds entries that occupy the boundaries (first and last
    /// buckets) of the hash table.
    #[inline]
    pub unsafe fn test_add_at_boundaries(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                TestAddAtBoundariesClosure<CSATestRunner>,
            >(TestAddAtBoundariesClosure::<CSATestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_all_interesting_initial_capacities(isolate, t);
    }

    /// Adds entries that occupy the boundaries of the hash table, then updates
    /// their values and property details.
    #[inline]
    pub unsafe fn test_update_at_boundaries(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                TestUpdateAtBoundariesClosure<CSATestRunner>,
            >(TestUpdateAtBoundariesClosure::<CSATestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_all_interesting_initial_capacities(isolate, t);
    }

    /// Adds entries that occupy the boundaries of the hash table, then updates
    /// their values and property details.
    #[inline]
    pub unsafe fn test_delete_at_boundaries(isolate: Ptr<Isolate>) {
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
            {
                // In this iteration, we delete the i-th element of |boundary_indices|.

                rt::object!(
                    function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
                    t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                        TestDeleteAtBoundariesClosure<CSATestRunner>,
                    >(TestDeleteAtBoundariesClosure::<CSATestRunner> {
                        i: i.p(),
                        _of: PhantomData
                    })
                );
                TestSequence::with_all_interesting_initial_capacities(isolate, t);
            }
            i = i.wrapping_add(1);
        }
    }

    /// Adds entries that occupy the boundaries of the hash table, then add
    /// further entries targeting the same buckets.
    #[inline]
    pub unsafe fn test_overwrite_present_at_boundaries(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                TestOverwritePresentAtBoundariesClosure<CSATestRunner>,
            >(TestOverwritePresentAtBoundariesClosure::<CSATestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_all_interesting_initial_capacities(isolate, t);
    }

    #[inline]
    pub unsafe fn test_empty(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        {
            rt::scoped!(vector<u32, allocator<u32>>, t = vector::from_initializer_list(initializer_list::<u32>::of(&[0])));
            rt::object!(
                function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
                t_2 = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                    SharedSwissTableTestsTestEmptyClosure<CSATestRunner>,
                >(SharedSwissTableTestsTestEmptyClosure::<CSATestRunner> {
                    _empty: 0,
                    _of: PhantomData
                })
            );
            TestSequence::with_initial_capacities(isolate, t.p(), t_2);
        }
        {
            rt::scoped!(vector<u32, allocator<u32>>, t = vector::from_initializer_list(initializer_list::<u32>::of(&[0])));
            rt::object!(
                function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
                t_2 = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                    SharedSwissTableTestsTestEmptyClosure_2<CSATestRunner>,
                >(SharedSwissTableTestsTestEmptyClosure_2::<CSATestRunner> {
                    _empty: 0,
                    _of: PhantomData
                })
            );
            TestSequence::with_initial_capacities(isolate, t.p(), t_2);
        }
        {
            rt::object!(
                function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
                t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                    SharedSwissTableTestsTestEmptyClosure_3<CSATestRunner>,
                >(SharedSwissTableTestsTestEmptyClosure_3::<CSATestRunner> {
                    _empty: 0,
                    _of: PhantomData
                })
            );
            TestSequence::with_initial_capacity(isolate, 0, t);
        }
        // Inplace rehashing and shrinking don't have CSA versions.
        if TestSequence::<CSATestRunner>::is_runtime_test::<false>() {
            {
                rt::object!(
                    function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
                    t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                        SharedSwissTableTestsTestEmptyClosure_4<CSATestRunner>,
                    >(SharedSwissTableTestsTestEmptyClosure_4::<CSATestRunner> {
                        _empty: 0,
                        _of: PhantomData
                    })
                );
                TestSequence::with_initial_capacity(isolate, 0, t);
            }
            rt::object!(
                function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
                t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                    SharedSwissTableTestsTestEmptyClosure_5<CSATestRunner>,
                >(SharedSwissTableTestsTestEmptyClosure_5::<CSATestRunner> {
                    _empty: 0,
                    _of: PhantomData
                })
            );
            TestSequence::with_initial_capacity(isolate, 0, t);
        }
    }

    /// We test that hash tables get resized/rehashed correctly by repeatedly
    /// adding an deleting elements.
    #[inline]
    pub unsafe fn test_resize1(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                TestResize1Closure<CSATestRunner>,
            >(TestResize1Closure::<CSATestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacity(isolate, 0, t);
    }

    /// Check that we resize exactly when expected.
    #[inline]
    pub unsafe fn test_resize2(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        rt::scoped!(vector<u32, allocator<u32>>, t = vector::from_initializer_list(initializer_list::<u32>::of(&[4, 8, 16, 128])));
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
            t_2 = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                TestResize2Closure<CSATestRunner>,
            >(TestResize2Closure::<CSATestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacities(isolate, t.p(), t_2);
    }

    /// There are certain capacities where we can fill every single bucket of the
    /// table before resizing (i.e., the max load factor is 100% for those
    /// particular configurations. Test that this works as intended.
    #[inline]
    pub unsafe fn test_at_full_capacity(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        // Determine those capacities, allowing 100% max load factor. We trust
        // max_usable_capacity to tell us which capacities that are (e.g., 4 and 8),
        // because we tested that function separately elsewhere.
        rt::scoped!(vector<u32, allocator<u32>>, capacities_allowing_full_utilization = vector::<u32, allocator<u32>>::new());
        let mut c = SwissNameDictionary::INITIAL_CAPACITY;
        while c <= SwissNameDictionary::GROUP_WIDTH {
            if SwissNameDictionary::max_usable_capacity(c) == c {
                capacities_allowing_full_utilization.push_back_copy(c);
            }
            c = c.wrapping_mul(2);
        }
        // DCHECK_IMPLIES(SwissNameDictionary::GROUP_WIDTH == 16, capacities_allowing_full_utilization.size() > 0);
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                TestAtFullCapacityClosure<CSATestRunner>,
            >(TestAtFullCapacityClosure::<CSATestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacities(isolate, capacities_allowing_full_utilization.p(), t);
    }

    #[inline]
    pub unsafe fn test_enumeration_order(isolate: Ptr<Isolate>) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }

    /// Make sure that keys with colliding H1 and same H2 don't get mixed up.
    #[inline]
    pub unsafe fn test_same_h2(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        let mut i: u32 = 0;
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                TestSameH2Closure<CSATestRunner>,
            >(TestSameH2Closure::<CSATestRunner> { i: i.p(), _of: PhantomData })
        );
        TestSequence::with_all_interesting_initial_capacities(isolate, t);
    }

    /// Check that we can delete a key and add it again.
    #[inline]
    pub unsafe fn test_re_add_same_key(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                TestReAddSameKeyClosure<CSATestRunner>,
            >(TestReAddSameKeyClosure::<CSATestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacity(isolate, 4, t);
    }

    /// Make sure that we continue probing if there is no match in the first
    /// group and that the quadratic probing for choosing subsequent groups to
    /// probe works as intended.
    #[inline]
    pub unsafe fn test_beyond_initial_group(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                TestBeyondInitialGroupClosure<CSATestRunner>,
            >(TestBeyondInitialGroupClosure::<CSATestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacity(isolate, 128, t);
    }

    /// Check that we correctly "wrap around" when probing the control table. This
    /// means that when we probe a group starting at a bucket such that there are
    /// fewer than GROUP_WIDTH buckets before the end of the control table, we
    /// (logically) continue at bucket 0. Note that actually, we use the copy of
    /// first group at the end of the control table.
    #[inline]
    pub unsafe fn test_wrap_around(isolate: Ptr<Isolate>) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }

    #[inline]
    pub unsafe fn test_rehash_inplace(isolate: Ptr<Isolate>) {
        // This test may fully fill the table and hardly depends on the underlying
        // shape (e.g., meta table structure). Thus not testing overly large
        // capacities.
        rt::scoped!(vector<u32, allocator<u32>>, capacities_to_test = vector::from_initializer_list(initializer_list::<u32>::of(&[4, 8, 16, 128, 1024])));
        if TestSequence::<CSATestRunner>::is_runtime_test::<false>() {
            rt::object!(
                function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
                t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                    TestRehashInplaceClosure<CSATestRunner>,
                >(TestRehashInplaceClosure::<CSATestRunner> { _empty: 0, _of: PhantomData })
            );
            TestSequence::with_initial_capacities(isolate, capacities_to_test.p(), t);
        }
    }

    #[inline]
    pub unsafe fn test_shrink(isolate: Ptr<Isolate>) {
        if TestSequence::<CSATestRunner>::is_runtime_test::<false>() {
            rt::object!(
                function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
                t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                    TestShrinkClosure<CSATestRunner>,
                >(TestShrinkClosure::<CSATestRunner> { _empty: 0, _of: PhantomData })
            );
            TestSequence::with_initial_capacity(isolate, 32, t);
        }
    }

    #[inline]
    pub unsafe fn test_shrink_to_initial(isolate: Ptr<Isolate>) {
        // When shrinking, we never go below SwissNameDictionary::INITIAL_CAPACITY.
        if TestSequence::<CSATestRunner>::is_runtime_test::<false>() {
            rt::object!(
                function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
                t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                    TestShrinkToInitialClosure<CSATestRunner>,
                >(TestShrinkToInitialClosure::<CSATestRunner> { _empty: 0, _of: PhantomData })
            );
            TestSequence::with_initial_capacity(isolate, 8, t);
        }
    }

    #[inline]
    pub unsafe fn test_shrink_on_delete(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<CSATestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<CSATestRunner>>::construct::<
                TestShrinkOnDeleteClosure<CSATestRunner>,
            >(TestShrinkOnDeleteClosure::<CSATestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacity(isolate, 32, t);
    }

    #[inline]
    pub unsafe fn test_copy(isolate: Ptr<Isolate>) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }
}

impl SharedSwissTableTests<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn test_allocation(isolate: Ptr<Isolate>) {
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                TestAllocationClosure<RuntimeTestRunner>,
            >(TestAllocationClosure::<RuntimeTestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_all_interesting_initial_capacities(isolate, t);
    }

    #[inline]
    pub unsafe fn test_simple_add(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                TestSimpleAddClosure<RuntimeTestRunner>,
            >(TestSimpleAddClosure::<RuntimeTestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacity(isolate, 4, t);
    }

    #[inline]
    pub unsafe fn test_simple_update(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                TestSimpleUpdateClosure<RuntimeTestRunner>,
            >(TestSimpleUpdateClosure::<RuntimeTestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacity(isolate, 4, t);
    }

    #[inline]
    pub unsafe fn test_simple_delete(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                TestSimpleDeleteClosure<RuntimeTestRunner>,
            >(TestSimpleDeleteClosure::<RuntimeTestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacity(isolate, 4, t);
    }

    #[inline]
    pub unsafe fn test_add_at_boundaries(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                TestAddAtBoundariesClosure<RuntimeTestRunner>,
            >(TestAddAtBoundariesClosure::<RuntimeTestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_all_interesting_initial_capacities(isolate, t);
    }

    #[inline]
    pub unsafe fn test_update_at_boundaries(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                TestUpdateAtBoundariesClosure<RuntimeTestRunner>,
            >(TestUpdateAtBoundariesClosure::<RuntimeTestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_all_interesting_initial_capacities(isolate, t);
    }

    #[inline]
    pub unsafe fn test_delete_at_boundaries(isolate: Ptr<Isolate>) {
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
            {
                // In this iteration, we delete the i-th element of |boundary_indices|.

                rt::object!(
                    function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
                    t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                        TestDeleteAtBoundariesClosure<RuntimeTestRunner>,
                    >(TestDeleteAtBoundariesClosure::<RuntimeTestRunner> {
                        i: i.p(),
                        _of: PhantomData
                    })
                );
                TestSequence::with_all_interesting_initial_capacities(isolate, t);
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn test_overwrite_present_at_boundaries(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                TestOverwritePresentAtBoundariesClosure<RuntimeTestRunner>,
            >(TestOverwritePresentAtBoundariesClosure::<RuntimeTestRunner> {
                _empty: 0,
                _of: PhantomData
            })
        );
        TestSequence::with_all_interesting_initial_capacities(isolate, t);
    }

    #[inline]
    pub unsafe fn test_empty(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        {
            rt::scoped!(vector<u32, allocator<u32>>, t = vector::from_initializer_list(initializer_list::<u32>::of(&[0])));
            rt::object!(
                function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
                t_2 = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                    SharedSwissTableTestsTestEmptyClosure<RuntimeTestRunner>,
                >(SharedSwissTableTestsTestEmptyClosure::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: PhantomData
                })
            );
            TestSequence::with_initial_capacities(isolate, t.p(), t_2);
        }
        {
            rt::scoped!(vector<u32, allocator<u32>>, t = vector::from_initializer_list(initializer_list::<u32>::of(&[0])));
            rt::object!(
                function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
                t_2 = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                    SharedSwissTableTestsTestEmptyClosure_2<RuntimeTestRunner>,
                >(SharedSwissTableTestsTestEmptyClosure_2::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: PhantomData
                })
            );
            TestSequence::with_initial_capacities(isolate, t.p(), t_2);
        }
        {
            rt::object!(
                function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
                t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                    SharedSwissTableTestsTestEmptyClosure_3<RuntimeTestRunner>,
                >(SharedSwissTableTestsTestEmptyClosure_3::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: PhantomData
                })
            );
            TestSequence::with_initial_capacity(isolate, 0, t);
        }
        // Inplace rehashing and shrinking don't have CSA versions.
        if TestSequence::<RuntimeTestRunner>::is_runtime_test::<true>() {
            {
                rt::object!(
                    function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
                    t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                        SharedSwissTableTestsTestEmptyClosure_4<RuntimeTestRunner>,
                    >(SharedSwissTableTestsTestEmptyClosure_4::<RuntimeTestRunner> {
                        _empty: 0,
                        _of: PhantomData
                    })
                );
                TestSequence::with_initial_capacity(isolate, 0, t);
            }
            rt::object!(
                function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
                t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                    SharedSwissTableTestsTestEmptyClosure_5<RuntimeTestRunner>,
                >(SharedSwissTableTestsTestEmptyClosure_5::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: PhantomData
                })
            );
            TestSequence::with_initial_capacity(isolate, 0, t);
        }
    }

    #[inline]
    pub unsafe fn test_resize1(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                TestResize1Closure<RuntimeTestRunner>,
            >(TestResize1Closure::<RuntimeTestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacity(isolate, 0, t);
    }

    #[inline]
    pub unsafe fn test_resize2(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        rt::scoped!(vector<u32, allocator<u32>>, t = vector::from_initializer_list(initializer_list::<u32>::of(&[4, 8, 16, 128])));
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
            t_2 = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                TestResize2Closure<RuntimeTestRunner>,
            >(TestResize2Closure::<RuntimeTestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacities(isolate, t.p(), t_2);
    }

    #[inline]
    pub unsafe fn test_at_full_capacity(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        // Determine those capacities, allowing 100% max load factor. We trust
        // max_usable_capacity to tell us which capacities that are (e.g., 4 and 8),
        // because we tested that function separately elsewhere.
        rt::scoped!(vector<u32, allocator<u32>>, capacities_allowing_full_utilization = vector::<u32, allocator<u32>>::new());
        let mut c = SwissNameDictionary::INITIAL_CAPACITY;
        while c <= SwissNameDictionary::GROUP_WIDTH {
            if SwissNameDictionary::max_usable_capacity(c) == c {
                capacities_allowing_full_utilization.push_back_copy(c);
            }
            c = c.wrapping_mul(2);
        }
        // DCHECK_IMPLIES(SwissNameDictionary::GROUP_WIDTH == 16, capacities_allowing_full_utilization.size() > 0);
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                TestAtFullCapacityClosure<RuntimeTestRunner>,
            >(TestAtFullCapacityClosure::<RuntimeTestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacities(isolate, capacities_allowing_full_utilization.p(), t);
    }

    #[inline]
    pub unsafe fn test_enumeration_order(isolate: Ptr<Isolate>) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }

    #[inline]
    pub unsafe fn test_same_h2(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        let mut i: u32 = 0;
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                TestSameH2Closure<RuntimeTestRunner>,
            >(TestSameH2Closure::<RuntimeTestRunner> { i: i.p(), _of: PhantomData })
        );
        TestSequence::with_all_interesting_initial_capacities(isolate, t);
    }

    #[inline]
    pub unsafe fn test_re_add_same_key(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                TestReAddSameKeyClosure<RuntimeTestRunner>,
            >(TestReAddSameKeyClosure::<RuntimeTestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacity(isolate, 4, t);
    }

    #[inline]
    pub unsafe fn test_beyond_initial_group(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                TestBeyondInitialGroupClosure<RuntimeTestRunner>,
            >(TestBeyondInitialGroupClosure::<RuntimeTestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacity(isolate, 128, t);
    }

    #[inline]
    pub unsafe fn test_wrap_around(isolate: Ptr<Isolate>) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }

    #[inline]
    pub unsafe fn test_rehash_inplace(isolate: Ptr<Isolate>) {
        // This test may fully fill the table and hardly depends on the underlying
        // shape (e.g., meta table structure). Thus not testing overly large
        // capacities.
        rt::scoped!(vector<u32, allocator<u32>>, capacities_to_test = vector::from_initializer_list(initializer_list::<u32>::of(&[4, 8, 16, 128, 1024])));
        if TestSequence::<RuntimeTestRunner>::is_runtime_test::<true>() {
            rt::object!(
                function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
                t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                    TestRehashInplaceClosure<RuntimeTestRunner>,
                >(TestRehashInplaceClosure::<RuntimeTestRunner> { _empty: 0, _of: PhantomData })
            );
            TestSequence::with_initial_capacities(isolate, capacities_to_test.p(), t);
        }
    }

    #[inline]
    pub unsafe fn test_shrink(isolate: Ptr<Isolate>) {
        if TestSequence::<RuntimeTestRunner>::is_runtime_test::<true>() {
            rt::object!(
                function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
                t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                    TestShrinkClosure<RuntimeTestRunner>,
                >(TestShrinkClosure::<RuntimeTestRunner> { _empty: 0, _of: PhantomData })
            );
            TestSequence::with_initial_capacity(isolate, 32, t);
        }
    }

    #[inline]
    pub unsafe fn test_shrink_to_initial(isolate: Ptr<Isolate>) {
        // When shrinking, we never go below SwissNameDictionary::INITIAL_CAPACITY.
        if TestSequence::<RuntimeTestRunner>::is_runtime_test::<true>() {
            rt::object!(
                function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
                t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                    TestShrinkToInitialClosure<RuntimeTestRunner>,
                >(TestShrinkToInitialClosure::<RuntimeTestRunner> { _empty: 0, _of: PhantomData })
            );
            TestSequence::with_initial_capacity(isolate, 8, t);
        }
    }

    #[inline]
    pub unsafe fn test_shrink_on_delete(isolate: Ptr<Isolate>) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::is_enabled() {
            return;
        }
        rt::object!(
            function<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>,
            t = function::<*const __policy_storage, *mut TestSequence<RuntimeTestRunner>>::construct::<
                TestShrinkOnDeleteClosure<RuntimeTestRunner>,
            >(TestShrinkOnDeleteClosure::<RuntimeTestRunner> { _empty: 0, _of: PhantomData })
        );
        TestSequence::with_initial_capacity(isolate, 32, t);
    }

    #[inline]
    pub unsafe fn test_copy(isolate: Ptr<Isolate>) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAllocationClosure<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestAllocationClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: CheckCounts + VerifyHeap,
    {
        // The test runner does the allocation automatically.
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::from_value_2(s.initial_capacity),
            optional_2::<u32>::from_value_i32(0),
            optional_2::<u32>::from_value_i32(0),
        );
        <TestSequence<TestRunner> as VerifyHeap>::verify_heap(&s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSimpleAddClosure<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestSimpleAddClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: CheckCounts + CheckKeyAbsent + Add + CheckDataAtKey,
    {
        let key1 =
            <DirectHandle<String>>::from_handle(s.isolate.factory().internalize_utf8_string(string_view::of(c"foo")));
        let value1 = s.isolate.factory().internalize_utf8_string(string_view::of(c"bar"));
        let details1 = PropertyDetails::with_kind(PropertyKind::Data, DONT_DELETE, PropertyCellType::NO_CELL, 0);
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::<u32>::from_value_i32(4),
            optional_2::<u32>::from_value_i32(0),
            optional_2::<u32>::from_value_i32(0),
        );
        <TestSequence<TestRunner> as CheckKeyAbsent>::check_key_absent(
            &s,
            <DirectHandle<Name>>::from_direct_handle(key1),
        );
        <TestSequence<TestRunner> as Add>::add(
            &(*s),
            <DirectHandle<Name>>::from_direct_handle(key1),
            DirectHandle::<Object, Handle<Object>>::from_handle_string(value1),
            details1,
        );
        <TestSequence<TestRunner> as CheckDataAtKey>::check_data_at_key(
            &s,
            <DirectHandle<Name>>::from_direct_handle(key1),
            *INDEX_UNKNOWN.p(),
            optional_3::<Handle<Object>>::from_value_3::<_, String>(value1),
            optional_3::from_value_2(details1),
        );
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::<u32>::from_value_i32(4),
            optional_2::<u32>::from_value_i32(1),
            optional_2::<u32>::from_value_i32(0),
        );
        let key2 = <DirectHandle<Symbol>>::from_handle(s.isolate.factory().new_symbol(AllocationType::Old));
        let value2 = handle::<_, Handle<Smi>>(Smi::from_int(123), s.isolate);
        let details2 = PropertyDetails::with_kind(PropertyKind::Data, DONT_DELETE, PropertyCellType::NO_CELL, 0);
        <TestSequence<TestRunner> as CheckKeyAbsent>::check_key_absent(
            &s,
            <DirectHandle<Name>>::from_direct_handle_symbol(key2),
        );
        <TestSequence<TestRunner> as Add>::add(
            &(*s),
            <DirectHandle<Name>>::from_direct_handle_symbol(key2),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(value2),
            details2,
        );
        <TestSequence<TestRunner> as CheckDataAtKey>::check_data_at_key(
            &s,
            <DirectHandle<Name>>::from_direct_handle_symbol(key2),
            *INDEX_UNKNOWN.p(),
            optional_3::<Handle<Object>>::from_value_3::<_, Smi>(value2),
            optional_3::from_value_2(details2),
        );
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::<u32>::from_value_i32(4),
            optional_2::<u32>::from_value_i32(2),
            optional_2::<u32>::from_value_i32(0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSimpleUpdateClosure<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestSimpleUpdateClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: Add + UpdateByKey + CheckDataAtKey + CheckCounts,
    {
        let key1 =
            <DirectHandle<String>>::from_handle(s.isolate.factory().internalize_utf8_string(string_view::of(c"foo")));
        let value1 =
            <DirectHandle<String>>::from_handle(s.isolate.factory().internalize_utf8_string(string_view::of(c"bar")));
        let details1 = PropertyDetails::with_kind(PropertyKind::Data, DONT_DELETE, PropertyCellType::NO_CELL, 0);
        <TestSequence<TestRunner> as Add>::add(
            &(*s),
            <DirectHandle<Name>>::from_direct_handle(key1),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle(value1),
            details1,
        );
        let key2 = <DirectHandle<Symbol>>::from_handle(s.isolate.factory().new_symbol(AllocationType::Old));
        let value2 = handle::<_, Handle<Smi>>(Smi::from_int(123), s.isolate);
        let details2 = PropertyDetails::with_kind(PropertyKind::Data, DONT_DELETE, PropertyCellType::NO_CELL, 0);
        <TestSequence<TestRunner> as Add>::add(
            &(*s),
            <DirectHandle<Name>>::from_direct_handle_symbol(key2),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(value2),
            details2,
        );
        // Until here same operations as in Test "Add".

        let value1_updated = handle::<_, Handle<Smi>>(Smi::from_int(456), s.isolate);
        let value2_updated = s.isolate.factory().internalize_utf8_string(string_view::of(c"updated"));
        let details1_updated = details2;
        let details2_updated = details1;
        <TestSequence<TestRunner> as UpdateByKey>::update_by_key(
            &s,
            <DirectHandle<Name>>::from_direct_handle(key1),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(value1_updated),
            details1_updated,
        );
        <TestSequence<TestRunner> as CheckDataAtKey>::check_data_at_key(
            &s,
            <DirectHandle<Name>>::from_direct_handle(key1),
            *INDEX_UNKNOWN.p(),
            optional_3::<Handle<Object>>::from_value_3::<_, Smi>(value1_updated),
            optional_3::from_value_2(details1_updated),
        );
        <TestSequence<TestRunner> as CheckDataAtKey>::check_data_at_key(
            &s,
            <DirectHandle<Name>>::from_direct_handle_symbol(key2),
            *INDEX_UNKNOWN.p(),
            optional_3::<Handle<Object>>::from_value_3::<_, Smi>(value2),
            optional_3::from_value_2(details2),
        );
        <TestSequence<TestRunner> as UpdateByKey>::update_by_key(
            &s,
            <DirectHandle<Name>>::from_direct_handle_symbol(key2),
            DirectHandle::<Object, Handle<Object>>::from_handle_string(value2_updated),
            details2_updated,
        );
        <TestSequence<TestRunner> as CheckDataAtKey>::check_data_at_key(
            &s,
            <DirectHandle<Name>>::from_direct_handle(key1),
            *INDEX_UNKNOWN.p(),
            optional_3::<Handle<Object>>::from_value_3::<_, Smi>(value1_updated),
            optional_3::from_value_2(details1_updated),
        );
        <TestSequence<TestRunner> as CheckDataAtKey>::check_data_at_key(
            &s,
            <DirectHandle<Name>>::from_direct_handle_symbol(key2),
            *INDEX_UNKNOWN.p(),
            optional_3::<Handle<Object>>::from_value_3::<_, String>(value2_updated),
            optional_3::from_value_2(details2_updated),
        );
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::<u32>::from_value_i32(4),
            optional_2::<u32>::from_value_i32(2),
            optional_2::<u32>::from_value_i32(0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSimpleDeleteClosure<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestSimpleDeleteClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: Add + DeleteByKey + CheckKeyAbsent + CheckDataAtKey + CheckCounts,
    {
        let key1 =
            <DirectHandle<String>>::from_handle(s.isolate.factory().internalize_utf8_string(string_view::of(c"foo")));
        let value1 =
            <DirectHandle<String>>::from_handle(s.isolate.factory().internalize_utf8_string(string_view::of(c"bar")));
        let details1 = PropertyDetails::with_kind(PropertyKind::Data, DONT_DELETE, PropertyCellType::NO_CELL, 0);
        <TestSequence<TestRunner> as Add>::add(
            &(*s),
            <DirectHandle<Name>>::from_direct_handle(key1),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle(value1),
            details1,
        );
        let key2 = <DirectHandle<Symbol>>::from_handle(s.isolate.factory().new_symbol(AllocationType::Old));
        let value2 = handle::<_, Handle<Smi>>(Smi::from_int(123), s.isolate);
        let details2 = PropertyDetails::with_kind(PropertyKind::Data, DONT_DELETE, PropertyCellType::NO_CELL, 0);
        <TestSequence<TestRunner> as Add>::add(
            &(*s),
            <DirectHandle<Name>>::from_direct_handle_symbol(key2),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(value2),
            details2,
        );
        // Until here same operations as in Test "Add".

        <TestSequence<TestRunner> as DeleteByKey>::delete_by_key(&s, <DirectHandle<Name>>::from_direct_handle(key1));
        <TestSequence<TestRunner> as CheckKeyAbsent>::check_key_absent(
            &s,
            <DirectHandle<Name>>::from_direct_handle(key1),
        );
        <TestSequence<TestRunner> as CheckDataAtKey>::check_data_at_key(
            &s,
            <DirectHandle<Name>>::from_direct_handle_symbol(key2),
            *INDEX_UNKNOWN.p(),
            optional_3::<Handle<Object>>::from_value_3::<_, Smi>(value2),
            optional_3::from_value_2(details2),
        );
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::<u32>::from_value_i32(4),
            optional_2::<u32>::from_value_i32(1),
            optional_2::<u32>::from_value_i32(1),
        );
        <TestSequence<TestRunner> as DeleteByKey>::delete_by_key(
            &s,
            <DirectHandle<Name>>::from_direct_handle_symbol(key2),
        );
        <TestSequence<TestRunner> as CheckKeyAbsent>::check_key_absent(
            &s,
            <DirectHandle<Name>>::from_direct_handle(key1),
        );
        <TestSequence<TestRunner> as CheckKeyAbsent>::check_key_absent(
            &s,
            <DirectHandle<Name>>::from_direct_handle_symbol(key2),
        );
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::<u32>::from_value_i32(4),
            optional_2::<u32>::from_value_i32(0),
            optional_2::<u32>::from_value_i32(0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAddAtBoundariesClosure<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestAddAtBoundariesClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: CheckCounts + Add + CheckDataAtKey,
    {
        SharedSwissTableTests::<TestRunner>::add_at_boundaries(s);
        let capacity = s.initial_capacity;
        rt::object!(vector<u32, allocator<u32>>, mut boundary_indices = TestSequence::<TestRunner>::boundary_indices(capacity));
        let size = boundary_indices.size() as u32;
        let mut count: i32 = 0;
        for index in rt::values(boundary_indices.begin_mut().__i, boundary_indices.end_mut().__i) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), index);
                add_str(key.p(), c"k".p(), t.live());
            }
            let _key = rt::guard(key.p());
            let mut value = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), index);
                add_str(value.p(), c"v".p(), t.live());
            }
            let _value = rt::guard(value.p());
            let details = SharedSwissTableTests::<TestRunner>::distinct_details(count, 0);
            count = count.wrapping_add(1);
            s.check_data_at_key_key(
                Ptr::to(
                    &mut rt::scoped(Key {
                        str_: string::new_copy(key.p()),
                        h1_override: FakeH1Opt::from_value(FakeH1::new(index.wrapping_add(BIG_MODULUS))),
                        h2_override: FakeH2Opt::new(),
                    })
                    .0,
                ),
                optional_3::from_value(InternalIndex::new(index as usize)),
                Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_value_3(value.p())).0),
                optional_3::from_value_2(details),
            );
        }
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::from_value_2(capacity),
            optional_2::from_value_2(size),
            optional_2::<u32>::from_value_i32(0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestUpdateAtBoundariesClosure<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestUpdateAtBoundariesClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: CheckCounts + Add + UpdateByKey + CheckDataAtKey,
    {
        SharedSwissTableTests::<TestRunner>::add_at_boundaries(s);
        let capacity = s.initial_capacity;
        rt::object!(vector<u32, allocator<u32>>, mut boundary_indices = TestSequence::<TestRunner>::boundary_indices(capacity));
        let size = boundary_indices.size() as i32;
        let mut count: i32 = 0;
        for index in rt::values(boundary_indices.begin_mut().__i, boundary_indices.end_mut().__i) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), index);
                add_str(key.p(), c"k".p(), t.live());
            }
            let _key = rt::guard(key.p());
            let mut value = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), index);
                add_str(value.p(), c"newv".p(), t.live());
            }
            let _value = rt::guard(value.p());
            // setting offset means getting other PropertyDetails than before
            let details = SharedSwissTableTests::<TestRunner>::distinct_details(count, size);
            count = count.wrapping_add(1);
            s.update_by_key_key(
                Ptr::to(
                    &mut rt::scoped(Key {
                        str_: string::new_copy(key.p()),
                        h1_override: FakeH1Opt::from_value(FakeH1::new(index.wrapping_add(BIG_MODULUS))),
                        h2_override: FakeH2Opt::new(),
                    })
                    .0,
                ),
                Ptr::to(&mut rt::scoped(string::new_copy(value.p())).0),
                details,
            );
        }
        count = 0;
        for index in rt::values(boundary_indices.begin_mut().__i, boundary_indices.end_mut().__i) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), index);
                add_str(key.p(), c"k".p(), t.live());
            }
            let _key = rt::guard(key.p());
            let mut value = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), index);
                add_str(value.p(), c"newv".p(), t.live());
            }
            let _value = rt::guard(value.p());
            let details = SharedSwissTableTests::<TestRunner>::distinct_details(count, size);
            count = count.wrapping_add(1);
            s.check_data_at_key_key(
                Ptr::to(
                    &mut rt::scoped(Key {
                        str_: string::new_copy(key.p()),
                        h1_override: FakeH1Opt::from_value(FakeH1::new(index.wrapping_add(BIG_MODULUS))),
                        h2_override: FakeH2Opt::new(),
                    })
                    .0,
                ),
                optional_3::from_value(InternalIndex::new(index as usize)),
                Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_value_3(value.p())).0),
                optional_3::from_value_2(details),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestDeleteAtBoundariesClosure<TestRunner> {
    pub i: Ptr<u32>,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestDeleteAtBoundariesClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: CheckCounts + Add + DeleteByKey + CheckKeyAbsent,
    {
        rt::object!(vector<u32, allocator<u32>>, mut boundary_indices = TestSequence::<TestRunner>::boundary_indices(s.initial_capacity));
        let number_of_entries = boundary_indices.size() as u32;
        // DCHECK_GE(count, number_of_entries);
        if *self.i >= number_of_entries {
            // Nothing to do.
            return;
        }
        SharedSwissTableTests::<TestRunner>::add_at_boundaries(s);
        let entry_to_delete = *boundary_indices.index_mut(*self.i as usize);
        let h1 = entry_to_delete.wrapping_add(BIG_MODULUS);
        // We know that the key in question was added at bucket
        // |entry_to_delete| by add_at_boundaries.
        let mut key = rt::room!(Key);
        {
            rt::temp!(t, string);
            to_string_u32(t.p().raw(), entry_to_delete);
            add_str(key.str_.p(), c"k".p(), t.live());
            key.h1_override = FakeH1Opt::from_value(FakeH1::new(h1));
            key.h2_override = FakeH2Opt::new();
        }
        let _key = rt::guard(key.p());
        s.delete_by_key_key(key.p());
        s.check_key_absent_key(key.p());
        // Account for the fact that a shrink-on-delete may have happened.
        let expected_capacity: u32 =
            if number_of_entries - 1 < s.initial_capacity / 4 { s.initial_capacity / 2 } else { s.initial_capacity };
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::from_value_2(expected_capacity),
            optional_2::from_value(number_of_entries - 1),
            optional_2::<u32>::new(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestOverwritePresentAtBoundariesClosure<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestOverwritePresentAtBoundariesClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: CheckCounts + Add + CheckDataAtKey,
    {
        SharedSwissTableTests::<TestRunner>::add_at_boundaries(s);
        let capacity = s.initial_capacity;
        rt::object!(vector<u32, allocator<u32>>, mut boundary_indices = TestSequence::<TestRunner>::boundary_indices(capacity));
        rt::scoped!(vector<string, allocator<string>>, keys = vector::<string, allocator<string>>::new());
        rt::scoped!(vector<string, allocator<string>>, values = vector::<string, allocator<string>>::new());
        rt::scoped!(vector<PropertyDetails, allocator<PropertyDetails>>, details = vector::<PropertyDetails, allocator<PropertyDetails>>::new());
        let mut count: i32 = 0;
        for index in rt::values(boundary_indices.begin_mut().__i, boundary_indices.end_mut().__i) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), index);
                add_str(key.p(), c"additional_k".p(), t.live());
            }
            let _key = rt::guard(key.p());
            let mut value = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), index);
                add_str(value.p(), c"additional_v".p(), t.live());
            }
            let _value = rt::guard(value.p());
            let d = SharedSwissTableTests::<TestRunner>::distinct_details(count, 0);
            count = count.wrapping_add(1);
            keys.push_back_copy_3(key.p());
            values.push_back_copy_3(value.p());
            details.push_back_copy(d);
            (*s).add_key(
                Ptr::to(
                    &mut rt::scoped(Key {
                        str_: string::new_copy(key.p()),
                        h1_override: FakeH1Opt::from_value(FakeH1::new(index.wrapping_add(BIG_MODULUS))),
                        h2_override: FakeH2Opt::new(),
                    })
                    .0,
                ),
                Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_value_3(value.p())).0),
                optional_3::from_value_2(d),
            );
        }
        count = 0;
        for entry in rt::values(boundary_indices.begin_mut().__i, boundary_indices.end_mut().__i) {
            rt::scoped!(string, key = string::new_copy(keys.index_mut(count as usize)));
            rt::scoped!(string, value = string::new_copy(values.index_mut(count as usize)));
            let d = *details.index_mut(count as usize);
            // We don't know the indices where the new entries will land.
            s.check_data_at_key_key(
                Ptr::to(
                    &mut rt::scoped(Key {
                        str_: string::new_copy(key.p()),
                        h1_override: FakeH1Opt::from_value(FakeH1::new(entry.wrapping_add(BIG_MODULUS))),
                        h2_override: FakeH2Opt::new(),
                    })
                    .0,
                ),
                optional_3::new(),
                Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_value_3(value.p())).0),
                optional_3::from_value_2(d),
            );
            count = count.wrapping_add(1);
        }
        // The entries added by add_at_boundaries must also still be there, at their
        // original indices.
        count = 0;
        for index in rt::values(boundary_indices.begin_mut().__i, boundary_indices.end_mut().__i) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), index);
                add_str(key.p(), c"k".p(), t.live());
            }
            let _key = rt::guard(key.p());
            let mut value = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), index);
                add_str(value.p(), c"v".p(), t.live());
            }
            let _value = rt::guard(value.p());
            let detail = *DISTINCT_PROPERTY_DETAILS.p().at(count as usize);
            count = count.wrapping_add(1);
            s.check_data_at_key_key(
                Ptr::to(
                    &mut rt::scoped(Key {
                        str_: string::new_copy(key.p()),
                        h1_override: FakeH1Opt::from_value(FakeH1::new(index.wrapping_add(BIG_MODULUS))),
                        h2_override: FakeH2Opt::new(),
                    })
                    .0,
                ),
                optional_3::from_value(InternalIndex::new(index as usize)),
                Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_value_3(value.p())).0),
                optional_3::from_value_2(detail),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTestsTestEmptyClosure<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> SharedSwissTableTestsTestEmptyClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: CheckKeyAbsent,
    {
        // FindEntry on empty table succeeds.
        s.check_key_absent_key(Ptr::to(
            &mut rt::scoped(Key {
                str_: string::with_value(c"some non-existing key".p(), rt::zeroed!(allocator<i8>)),
                h1_override: FakeH1Opt::new(),
                h2_override: FakeH2Opt::new(),
            })
            .0,
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTestsTestEmptyClosure_2<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> SharedSwissTableTestsTestEmptyClosure_2<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: Add + CheckDataAtKey + CheckCounts,
    {
        let d = PropertyDetails::empty(PropertyCellType::NO_CELL);
        // Adding to empty table causes resize.
        (*s).add_key(
            Ptr::to(
                &mut rt::scoped(Key {
                    str_: string::with_value(c"some key".p(), rt::zeroed!(allocator<i8>)),
                    h1_override: FakeH1Opt::new(),
                    h2_override: FakeH2Opt::new(),
                })
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(OptionalStringBasicString::from_value_i8::<11>(Ptr::new(rt::literal(b"some value\0"))))
                    .0,
            ),
            optional_3::from_value_2(d),
        );
        s.check_data_at_key_key(
            Ptr::to(
                &mut rt::scoped(Key {
                    str_: string::with_value(c"some key".p(), rt::zeroed!(allocator<i8>)),
                    h1_override: FakeH1Opt::new(),
                    h2_override: FakeH2Opt::new(),
                })
                .0,
            ),
            *INDEX_UNKNOWN.p(),
            Ptr::to(
                &mut rt::scoped(OptionalStringBasicString::from_value_i8::<11>(Ptr::new(rt::literal(b"some value\0"))))
                    .0,
            ),
            optional_3::from_value_2(d),
        );
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::from_value_2(SwissNameDictionary::INITIAL_CAPACITY),
            optional_2::<u32>::from_value_i32(1),
            optional_2::<u32>::from_value_i32(0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTestsTestEmptyClosure_3<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> SharedSwissTableTestsTestEmptyClosure_3<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: CheckEnumerationOrder,
    {
        <TestSequence<TestRunner> as CheckEnumerationOrder>::check_enumeration_order(
            &s,
            Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTestsTestEmptyClosure_4<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> SharedSwissTableTestsTestEmptyClosure_4<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: RehashInplace + CheckCounts + VerifyHeap,
    {
        <TestSequence<TestRunner> as RehashInplace>::rehash_inplace(&s);
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::<u32>::from_value_i32(0),
            optional_2::<u32>::from_value_i32(0),
            optional_2::<u32>::from_value_i32(0),
        );
        <TestSequence<TestRunner> as VerifyHeap>::verify_heap(&s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTestsTestEmptyClosure_5<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> SharedSwissTableTestsTestEmptyClosure_5<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: Shrink + CheckCounts + VerifyHeap,
    {
        <TestSequence<TestRunner> as Shrink>::shrink(&s);
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::<u32>::from_value_i32(0),
            optional_2::<u32>::from_value_i32(0),
            optional_2::<u32>::from_value_i32(0),
        );
        <TestSequence<TestRunner> as VerifyHeap>::verify_heap(&s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResize1Closure<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestResize1Closure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: Add + DeleteByKey + CheckCounts + CheckDataAtKey + VerifyHeap,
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
                let mut key = rt::room!(string);
                {
                    rt::temp!(t, string);
                    to_string(t.p().raw(), offset.wrapping_add(i));
                    add_str(key.p(), c"key".p(), t.live());
                }
                let _key = rt::guard(key.p());
                let mut value = rt::room!(string);
                {
                    rt::temp!(t, string);
                    to_string(t.p().raw(), offset.wrapping_add(i));
                    add_str(value.p(), c"value".p(), t.live());
                }
                let _value = rt::guard(value.p());
                (*s).add_key(
                    Ptr::to(
                        &mut rt::scoped(Key {
                            str_: string::new_copy(key.p()),
                            h1_override: FakeH1Opt::new(),
                            h2_override: FakeH2Opt::new(),
                        })
                        .0,
                    ),
                    Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_value_3(value.p())).0),
                    optional_3::from_value(SharedSwissTableTests::<TestRunner>::distinct_details(i, offset)),
                );
                added = added.wrapping_add(1);
            }
            let mut i: i32 = 0;
            while i < count {
                'next: {
                    if offset.wrapping_add(i) == 0 {
                        break 'next;
                    }
                    let mut key = rt::room!(string);
                    {
                        rt::temp!(t, string);
                        to_string(t.p().raw(), offset.wrapping_add(i));
                        add_str(key.p(), c"key".p(), t.live());
                    }
                    let _key = rt::guard(key.p());
                    s.delete_by_key_key(Ptr::to(
                        &mut rt::scoped(Key {
                            str_: string::new_copy(key.p()),
                            h1_override: FakeH1Opt::new(),
                            h2_override: FakeH2Opt::new(),
                        })
                        .0,
                    ));
                    deleted = deleted.wrapping_add(1);
                }
                i = i.wrapping_add(2);
            }
            <TestSequence<TestRunner> as CheckCounts>::check_counts(
                &s,
                *NO_UINT32.p(),
                optional_2::from_value(added.wrapping_sub(deleted)),
                *NO_UINT32.p(),
            );
            offset = offset.wrapping_add(count);
            exponent += 1;
        }
        // Some internal consistency checks on the test itself:
        // DCHECK_EQ((1 << (max_exponent + 1)) - 1, offset);
        // DCHECK_EQ(static_cast<uint32_t>(offset), added);
        // DCHECK_EQ(static_cast<uint32_t>(offset / 2), deleted);
        // Check that those entries that we expect are indeed present.
        let mut i: i32 = 0;
        while i < offset {
            {
                let mut key = rt::room!(string);
                {
                    rt::temp!(t, string);
                    to_string(t.p().raw(), i);
                    add_str(key.p(), c"key".p(), t.live());
                }
                let _key = rt::guard(key.p());
                let mut value = rt::room!(string);
                {
                    rt::temp!(t, string);
                    to_string(t.p().raw(), i);
                    add_str(value.p(), c"value".p(), t.live());
                }
                let _value = rt::guard(value.p());
                s.check_data_at_key_key(
                    Ptr::to(
                        &mut rt::scoped(Key {
                            str_: string::new_copy(key.p()),
                            h1_override: FakeH1Opt::new(),
                            h2_override: FakeH2Opt::new(),
                        })
                        .0,
                    ),
                    *INDEX_UNKNOWN.p(),
                    Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_value_3(value.p())).0),
                    optional_3::from_value(SharedSwissTableTests::<TestRunner>::distinct_details(i, 0)),
                );
            }
            i = i.wrapping_add(2);
        }
        <TestSequence<TestRunner> as VerifyHeap>::verify_heap(&s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResize2Closure<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestResize2Closure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: Add + CheckCounts,
    {
        let count = SwissNameDictionary::max_usable_capacity(s.initial_capacity);
        SharedSwissTableTests::<TestRunner>::add_multiple(
            s,
            count,
            Ptr::to(&mut rt::scoped(string::with_value(c"resize2".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"value".p(), rt::zeroed!(allocator<i8>))).0),
        );
        // No resize:
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::from_value_2(s.initial_capacity),
            optional_2::from_value_2(count),
            optional_2::<u32>::from_value_i32(0),
        );
        {
            rt::scoped!(
                Key,
                t = Key {
                    str_: string::with_value(c"key causing resize".p(), rt::zeroed!(allocator<i8>)),
                    h1_override: FakeH1Opt::new(),
                    h2_override: FakeH2Opt::new()
                }
            );
            rt::object!(t_2 = OptionalStringBasicString::construct_copy_optional(NO_VALUE.p()));
            (*s).add_key(t.p(), t_2, *NO_DETAILS.p());
        }
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::<u32>::from_value(2u32.wrapping_mul(s.initial_capacity)),
            optional_2::from_value(count.wrapping_add(1)),
            optional_2::<u32>::from_value_i32(0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAtFullCapacityClosure<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestAtFullCapacityClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: Add + CheckCounts + CheckDataAtKey + CheckEnumerationOrder + CheckKeyAbsent,
    {
        SharedSwissTableTests::<TestRunner>::add_multiple(
            s,
            s.initial_capacity,
            Ptr::to(&mut rt::scoped(string::with_value(c"k_full_capacity".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"v_full_capacity".p(), rt::zeroed!(allocator<i8>))).0),
        );
        // No resize must have happened.
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::from_value_2(s.initial_capacity),
            optional_2::from_value_2(s.initial_capacity),
            optional_2::<u32>::from_value_i32(0),
        );
        SharedSwissTableTests::<TestRunner>::check_multiple(
            s,
            s.initial_capacity,
            Ptr::to(&mut rt::scoped(string::with_value(c"k_full_capacity".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"v_full_capacity".p(), rt::zeroed!(allocator<i8>))).0),
            0,
        );
        // Must make sure that the first |SwissNameDictionary::GROUP_WIDTH|
        // entries of the ctrl table contain a kEmpty, so that an unsuccessful
        // search stop, instead of going into an infinite loop. Therefore,
        // search for a fake key whose H1 is 0, making us start from ctrl
        // table bucket 0.
        s.check_key_absent_key(Ptr::to(
            &mut rt::scoped(Key {
                str_: string::with_value(c"non_existing_key".p(), rt::zeroed!(allocator<i8>)),
                h1_override: FakeH1Opt::from_value(FakeH1::new(0)),
                h2_override: FakeH2Opt::from_value(FakeH2 { value: 1 }),
            })
            .0,
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSameH2Closure<TestRunner> {
    pub i: Ptr<u32>,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestSameH2Closure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: Add + CheckDataAtKey + DeleteByKey + CheckHasKey + CheckKeyAbsent,
    {
        // Let's try a few different values for h1, starting at big_modulus;.
        let first_h1 = (*self.i).wrapping_mul(13).wrapping_add(BIG_MODULUS);
        let second_h1 = first_h1.wrapping_add(s.initial_capacity);
        let first_entry: u32 = rt::rem(first_h1, s.initial_capacity);
        let second_entry: u32 = rt::rem(first_h1.wrapping_add(1), s.initial_capacity);
        // Add two keys with same H1 modulo capacity and same H2.
        rt::scoped!(
            Key,
            _1 = Key {
                str_: string::with_value(c"first_key".p(), rt::zeroed!(allocator<i8>)),
                h1_override: FakeH1Opt::from_value(FakeH1::new(first_h1)),
                h2_override: FakeH2Opt::from_value(FakeH2 { value: 42 })
            }
        );
        rt::scoped!(
            Key,
            _2 = Key {
                str_: string::with_value(c"second_key".p(), rt::zeroed!(allocator<i8>)),
                h1_override: FakeH1Opt::from_value(FakeH1::new(second_h1)),
                h2_override: FakeH2Opt::from_value(FakeH2 { value: 42 })
            }
        );
        (*s).add_key(
            _1.p(),
            Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_value_i8::<3>(Ptr::new(rt::literal(b"v1\0")))).0),
            *NO_DETAILS.p(),
        );
        (*s).add_key(
            _2.p(),
            Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_value_i8::<3>(Ptr::new(rt::literal(b"v2\0")))).0),
            *NO_DETAILS.p(),
        );
        s.check_data_at_key_key(
            _1.p(),
            optional_3::from_value(InternalIndex::new(first_entry as usize)),
            Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_value_i8::<3>(Ptr::new(rt::literal(b"v1\0")))).0),
            *NO_DETAILS.p(),
        );
        s.check_data_at_key_key(
            _2.p(),
            optional_3::from_value(InternalIndex::new(second_entry as usize)),
            Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_value_i8::<3>(Ptr::new(rt::literal(b"v2\0")))).0),
            *NO_DETAILS.p(),
        );
        // Deletion works, too.
        s.delete_by_key_key(_2.p());
        <TestSequence<TestRunner> as CheckHasKey>::check_has_key(&s, _1.p());
        s.check_key_absent_key(_2.p());
        *self.i.m() = (*self.i).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestReAddSameKeyClosure<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestReAddSameKeyClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: Add + DeleteByKey + CheckDataAtKey + CheckEnumerationOrder,
    {
        (*s).add_key(
            Ptr::to(
                &mut rt::scoped(Key {
                    str_: string::with_value(c"some_key".p(), rt::zeroed!(allocator<i8>)),
                    h1_override: FakeH1Opt::new(),
                    h2_override: FakeH2Opt::new(),
                })
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(OptionalStringBasicString::from_value_i8::<11>(Ptr::new(rt::literal(b"some_value\0"))))
                    .0,
            ),
            optional_3::from_value(SharedSwissTableTests::<TestRunner>::distinct_details(0, 0)),
        );
        s.delete_by_key_key(Ptr::to(
            &mut rt::scoped(Key {
                str_: string::with_value(c"some_key".p(), rt::zeroed!(allocator<i8>)),
                h1_override: FakeH1Opt::new(),
                h2_override: FakeH2Opt::new(),
            })
            .0,
        ));
        (*s).add_key(
            Ptr::to(
                &mut rt::scoped(Key {
                    str_: string::with_value(c"some_key".p(), rt::zeroed!(allocator<i8>)),
                    h1_override: FakeH1Opt::new(),
                    h2_override: FakeH2Opt::new(),
                })
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(OptionalStringBasicString::from_value_i8::<10>(Ptr::new(rt::literal(b"new_value\0"))))
                    .0,
            ),
            optional_3::from_value(SharedSwissTableTests::<TestRunner>::distinct_details(1, 0)),
        );
        s.check_data_at_key_key(
            Ptr::to(
                &mut rt::scoped(Key {
                    str_: string::with_value(c"some_key".p(), rt::zeroed!(allocator<i8>)),
                    h1_override: FakeH1Opt::new(),
                    h2_override: FakeH2Opt::new(),
                })
                .0,
            ),
            *INDEX_UNKNOWN.p(),
            Ptr::to(
                &mut rt::scoped(OptionalStringBasicString::from_value_i8::<10>(Ptr::new(rt::literal(b"new_value\0"))))
                    .0,
            ),
            optional_3::from_value(SharedSwissTableTests::<TestRunner>::distinct_details(1, 0)),
        );
        <TestSequence<TestRunner> as CheckEnumerationOrder>::check_enumeration_order(
            &s,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    &rt::scoped([string::with_value(c"some_key".p(), rt::zeroed!(allocator<i8>))]).0,
                )))
                .0,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBeyondInitialGroupClosure<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestBeyondInitialGroupClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: Add + CheckDataAtKey + DeleteByKey,
    {
        let h1: u32 = 33; // Arbitrarily chosen.
        let count: u32 = 37; // Will lead to more than 2 groups being filled.
        for i in 0..count {
            let mut key = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), i);
                add_str(key.p(), c"key".p(), t.live());
            }
            let _key = rt::guard(key.p());
            let mut value = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string_u32(t.p().raw(), i);
                add_str(value.p(), c"value".p(), t.live());
            }
            let _value = rt::guard(value.p());
            (*s).add_key(
                Ptr::to(
                    &mut rt::scoped(Key {
                        str_: string::new_copy(key.p()),
                        h1_override: FakeH1Opt::from_value(FakeH1::new(h1)),
                        h2_override: FakeH2Opt::new(),
                    })
                    .0,
                ),
                Ptr::to(&mut rt::scoped(OptionalStringBasicString::from_value_3(value.p())).0),
                *NO_DETAILS.p(),
            );
        }
        s.check_data_at_key_key(
            Ptr::to(
                &mut rt::scoped(Key {
                    str_: string::with_value(c"key36".p(), rt::zeroed!(allocator<i8>)),
                    h1_override: FakeH1Opt::from_value(FakeH1::new(h1)),
                    h2_override: FakeH2Opt::new(),
                })
                .0,
            ),
            *INDEX_UNKNOWN.p(),
            Ptr::to(
                &mut rt::scoped(OptionalStringBasicString::from_value_i8::<8>(Ptr::new(rt::literal(b"value36\0")))).0,
            ),
            *NO_DETAILS.p(),
        );
        // Deleting something shouldn't disturb further additions.
        s.delete_by_key_key(Ptr::to(
            &mut rt::scoped(Key {
                str_: string::with_value(c"key14".p(), rt::zeroed!(allocator<i8>)),
                h1_override: FakeH1Opt::from_value(FakeH1::new(h1)),
                h2_override: FakeH2Opt::new(),
            })
            .0,
        ));
        s.delete_by_key_key(Ptr::to(
            &mut rt::scoped(Key {
                str_: string::with_value(c"key15".p(), rt::zeroed!(allocator<i8>)),
                h1_override: FakeH1Opt::from_value(FakeH1::new(h1)),
                h2_override: FakeH2Opt::new(),
            })
            .0,
        ));
        s.delete_by_key_key(Ptr::to(
            &mut rt::scoped(Key {
                str_: string::with_value(c"key16".p(), rt::zeroed!(allocator<i8>)),
                h1_override: FakeH1Opt::from_value(FakeH1::new(h1)),
                h2_override: FakeH2Opt::new(),
            })
            .0,
        ));
        s.delete_by_key_key(Ptr::to(
            &mut rt::scoped(Key {
                str_: string::with_value(c"key17".p(), rt::zeroed!(allocator<i8>)),
                h1_override: FakeH1Opt::from_value(FakeH1::new(h1)),
                h2_override: FakeH2Opt::new(),
            })
            .0,
        ));
        (*s).add_key(
            Ptr::to(
                &mut rt::scoped(Key {
                    str_: string::with_value(c"key37".p(), rt::zeroed!(allocator<i8>)),
                    h1_override: FakeH1Opt::from_value(FakeH1::new(h1)),
                    h2_override: FakeH2Opt::new(),
                })
                .0,
            ),
            Ptr::to(
                &mut rt::scoped(OptionalStringBasicString::from_value_i8::<8>(Ptr::new(rt::literal(b"value37\0")))).0,
            ),
            *NO_DETAILS.p(),
        );
        s.check_data_at_key_key(
            Ptr::to(
                &mut rt::scoped(Key {
                    str_: string::with_value(c"key37".p(), rt::zeroed!(allocator<i8>)),
                    h1_override: FakeH1Opt::from_value(FakeH1::new(h1)),
                    h2_override: FakeH2Opt::new(),
                })
                .0,
            ),
            *INDEX_UNKNOWN.p(),
            Ptr::to(
                &mut rt::scoped(OptionalStringBasicString::from_value_i8::<8>(Ptr::new(rt::literal(b"value37\0")))).0,
            ),
            *NO_DETAILS.p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRehashInplaceClosure<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestRehashInplaceClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>:
            Add + DeleteByKey + CheckCounts + RehashInplace + CheckDataAtKey + CheckEnumerationOrder,
    {
        if s.initial_capacity <= 8 {
            // Add 3 elements, which will not cause a resize. Then delete the
            // first key before rehasing.

            SharedSwissTableTests::<TestRunner>::add_multiple(
                s,
                3,
                Ptr::to(&mut rt::scoped(string::with_value(c"key".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(c"value".p(), rt::zeroed!(allocator<i8>))).0),
            );
            s.delete_by_key_key(Ptr::to(
                &mut rt::scoped(Key {
                    str_: string::with_value(c"key0".p(), rt::zeroed!(allocator<i8>)),
                    h1_override: FakeH1Opt::new(),
                    h2_override: FakeH2Opt::new(),
                })
                .0,
            ));
            // We shouldn't have done a resize on deletion or addition:
            <TestSequence<TestRunner> as CheckCounts>::check_counts(
                &s,
                optional_2::from_value_2(s.initial_capacity),
                optional_2::<u32>::from_value_i32(2),
                optional_2::<u32>::from_value_i32(1),
            );
            <TestSequence<TestRunner> as RehashInplace>::rehash_inplace(&s);
            s.check_data_at_key_key(
                Ptr::to(
                    &mut rt::scoped(Key {
                        str_: string::with_value(c"key1".p(), rt::zeroed!(allocator<i8>)),
                        h1_override: FakeH1Opt::new(),
                        h2_override: FakeH2Opt::new(),
                    })
                    .0,
                ),
                *INDEX_UNKNOWN.p(),
                Ptr::to(
                    &mut rt::scoped(OptionalStringBasicString::from_value_i8::<7>(Ptr::new(rt::literal(b"value1\0"))))
                        .0,
                ),
                *NO_DETAILS.p(),
            );
            s.check_data_at_key_key(
                Ptr::to(
                    &mut rt::scoped(Key {
                        str_: string::with_value(c"key2".p(), rt::zeroed!(allocator<i8>)),
                        h1_override: FakeH1Opt::new(),
                        h2_override: FakeH2Opt::new(),
                    })
                    .0,
                ),
                *INDEX_UNKNOWN.p(),
                Ptr::to(
                    &mut rt::scoped(OptionalStringBasicString::from_value_i8::<7>(Ptr::new(rt::literal(b"value2\0"))))
                        .0,
                ),
                *NO_DETAILS.p(),
            );
            <TestSequence<TestRunner> as CheckEnumerationOrder>::check_enumeration_order(
                &s,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                        &rt::scoped([
                            string::with_value(c"key1".p(), rt::zeroed!(allocator<i8>)),
                            string::with_value(c"key2".p(), rt::zeroed!(allocator<i8>)),
                        ])
                        .0,
                    )))
                    .0,
                ),
            );
        } else {
            let count = SwissNameDictionary::max_usable_capacity(s.initial_capacity).wrapping_sub(5);
            SharedSwissTableTests::<TestRunner>::add_multiple(
                s,
                count,
                Ptr::to(&mut rt::scoped(string::with_value(c"key".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(&mut rt::scoped(string::with_value(c"value".p(), rt::zeroed!(allocator<i8>))).0),
            );
            s.delete_by_key_key(Ptr::to(
                &mut rt::scoped(Key {
                    str_: string::with_value(c"key1".p(), rt::zeroed!(allocator<i8>)),
                    h1_override: FakeH1Opt::new(),
                    h2_override: FakeH2Opt::new(),
                })
                .0,
            ));
            s.delete_by_key_key(Ptr::to(
                &mut rt::scoped(Key {
                    str_: string::with_value(c"key2".p(), rt::zeroed!(allocator<i8>)),
                    h1_override: FakeH1Opt::new(),
                    h2_override: FakeH2Opt::new(),
                })
                .0,
            ));
            {
                rt::temp!(t, string);
                rt::temp!(t_2, Key);
                s.delete_by_key_key({
                    let v = t_2.p();
                    to_string_u32(t.p().raw(), count.wrapping_sub(1));
                    add_str(v.str_.p(), c"key".p(), t.live());
                    v.m().h1_override = FakeH1Opt::new();
                    v.m().h2_override = FakeH2Opt::new();
                    t_2.live()
                });
            }
            // We shouldn't have done a resize on deletion or addition:
            <TestSequence<TestRunner> as CheckCounts>::check_counts(
                &s,
                optional_2::from_value_2(s.initial_capacity),
                optional_2::from_value(count.wrapping_sub(3)),
                optional_2::<u32>::from_value_i32(3),
            );
            <TestSequence<TestRunner> as RehashInplace>::rehash_inplace(&s);
            rt::scoped!(vector<string, allocator<string>>, expected_enum_order = vector::<string, allocator<string>>::new());
            for i in 0..count {
                if i == 1 || i == 2 || i == count - 1 {
                    // These are the keys we deleted.
                    continue;
                }
                let mut key = rt::room!(string);
                {
                    rt::temp!(t, string);
                    to_string_u32(t.p().raw(), i);
                    add_str(key.p(), c"key".p(), t.live());
                }
                let _key = rt::guard(key.p());
                let d = *DISTINCT_PROPERTY_DETAILS.p().index(rt::rem(i as usize, DISTINCT_PROPERTY_DETAILS.p().size()));
                {
                    rt::scoped!(
                        Key,
                        t = Key {
                            str_: string::new_copy(key.p()),
                            h1_override: FakeH1Opt::new(),
                            h2_override: FakeH2Opt::new()
                        }
                    );
                    let a = *INDEX_UNKNOWN.p();
                    rt::temp!(t_2, string);
                    to_string_u32(t_2.p().raw(), i);
                    rt::object!(string, t_3 = add_str(c"value".p(), t_2.live()));
                    rt::scoped!(OptionalStringBasicString, t_4 = OptionalStringBasicString::from_value(t_3));
                    s.check_data_at_key_key(t.p(), a, t_4.p(), optional_3::from_value_2(d));
                }
                expected_enum_order.push_back_copy_3(key.p());
            }
            <TestSequence<TestRunner> as CheckEnumerationOrder>::check_enumeration_order(&s, expected_enum_order.p());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestShrinkClosure<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestShrinkClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: Add + Shrink + CheckDataAtKey + CheckEnumerationOrder + CheckCounts + VerifyHeap,
    {
        // Filling less than a forth of the table:
        let count: u32 = 4;
        SharedSwissTableTests::<TestRunner>::add_multiple(
            s,
            count,
            Ptr::to(&mut rt::scoped(string::with_value(c"key".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"value".p(), rt::zeroed!(allocator<i8>))).0),
        );
        <TestSequence<TestRunner> as Shrink>::shrink(&s);
        SharedSwissTableTests::<TestRunner>::check_multiple(
            s,
            count,
            Ptr::to(&mut rt::scoped(string::with_value(c"key".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"value".p(), rt::zeroed!(allocator<i8>))).0),
            0,
        );
        // Shrink doesn't shrink to fit, but only halves the capacity.
        let expected_capacity = s.initial_capacity / 2;
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::from_value_2(expected_capacity),
            optional_2::<u32>::from_value_i32(4),
            optional_2::<u32>::from_value_i32(0),
        );
        <TestSequence<TestRunner> as CheckEnumerationOrder>::check_enumeration_order(
            &s,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    &rt::scoped([
                        string::with_value(c"key0".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"key1".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"key2".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"key3".p(), rt::zeroed!(allocator<i8>)),
                    ])
                    .0,
                )))
                .0,
            ),
        );
        <TestSequence<TestRunner> as VerifyHeap>::verify_heap(&s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestShrinkToInitialClosure<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestShrinkToInitialClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: Shrink + CheckCounts,
    {
        <TestSequence<TestRunner> as Shrink>::shrink(&s);
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::from_value_2(SwissNameDictionary::INITIAL_CAPACITY),
            optional_2::<u32>::from_value_i32(0),
            optional_2::<u32>::from_value_i32(0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestShrinkOnDeleteClosure<TestRunner> {
    pub _empty: u8,
    pub _of: PhantomData<TestRunner>,
}

impl<TestRunner: Copy> TestShrinkOnDeleteClosure<TestRunner> {
    #[inline]
    pub unsafe fn call(&self, s: Ptr<TestSequence<TestRunner>>)
    where
        TestSequence<TestRunner>: Add + DeleteByKey + CheckCounts,
    {
        // Adds key0 ... key9:
        SharedSwissTableTests::<TestRunner>::add_multiple(
            s,
            10,
            Ptr::to(&mut rt::scoped(string::with_value(c"key".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"value".p(), rt::zeroed!(allocator<i8>))).0),
        );
        // We remove some entries. Each time less than a forth of the table is
        // used by present entries, it's shrunk to half.

        s.delete_by_key_key(Ptr::to(
            &mut rt::scoped(Key {
                str_: string::with_value(c"key9".p(), rt::zeroed!(allocator<i8>)),
                h1_override: FakeH1Opt::new(),
                h2_override: FakeH2Opt::new(),
            })
            .0,
        ));
        s.delete_by_key_key(Ptr::to(
            &mut rt::scoped(Key {
                str_: string::with_value(c"key8".p(), rt::zeroed!(allocator<i8>)),
                h1_override: FakeH1Opt::new(),
                h2_override: FakeH2Opt::new(),
            })
            .0,
        ));
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::<u32>::from_value_i32(32),
            optional_2::<u32>::from_value_i32(8),
            optional_2::<u32>::from_value_i32(2),
        );
        s.delete_by_key_key(Ptr::to(
            &mut rt::scoped(Key {
                str_: string::with_value(c"key7".p(), rt::zeroed!(allocator<i8>)),
                h1_override: FakeH1Opt::new(),
                h2_override: FakeH2Opt::new(),
            })
            .0,
        ));
        // Deleted count is 0 after rehash.
        <TestSequence<TestRunner> as CheckCounts>::check_counts(
            &s,
            optional_2::<u32>::from_value_i32(16),
            optional_2::<u32>::from_value_i32(7),
            optional_2::<u32>::from_value_i32(0),
        );
    }
}

pub trait CheckCounts: Sized {
    unsafe fn check_counts(&self, capacity: optional_2<u32>, elements: optional_2<u32>, deleted: optional_2<u32>);
}

pub trait CheckEnumerationOrder: Sized {
    unsafe fn check_enumeration_order(&self, keys: Ptr<vector<string, allocator<string>>>);
}

pub trait VerifyHeap: Sized {
    unsafe fn verify_heap(&self);
}

pub trait RehashInplace: Sized {
    unsafe fn rehash_inplace(&self);
}

pub trait Shrink: Sized {
    unsafe fn shrink(&self);
}

pub trait CheckHasKey: Sized {
    unsafe fn check_has_key(&self, expected_key: Ptr<Key>);
}
