// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-name-dictionary-shared-tests.h

use crate::lib::__functional::function::{__Cr_function_fn_b5f4b, __Cr_function_fn_e37d6};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_string_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_BigO, vector_PropertyDetails, vector_string};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8_3740, string};
use crate::lib::string_view::basic_string_view;
use crate::src::common::globals::allocation_type;
use crate::src::copies::lib::string::op_add_i8_char_traits_i8_allocator_i8_string_ref;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, handle_Smi};
use crate::src::heap::factory::Factory;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::{DONT_DELETE, PropertyDetails, property_cell_type, property_kind};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::test_::unittests::objects::swiss_name_dictionary_csa_unittest::CSATestRunner;
use crate::test_::unittests::objects::swiss_name_dictionary_infra::{
    FakeH1, FakeH2, Key, TestSequence, distinct_property_details, kIndexUnknown, kNoDetails, kNoUint32, kNoValue,
};
use crate::test_::unittests::objects::swiss_name_dictionary_unittest::RuntimeTestRunner;
use crate::third_party::libc__::src::src::string::{to_string_i32, to_string_u32};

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
pub const kBigModulus: u32 = 1 << 22;

impl<TestRunner: Copy> SharedSwissTableTests<TestRunner> {
    /// Returns elements from TS::distinct_property_details in a deterministic
    /// order. Subsequent calls with increasing |index| (and the same |offset|)
    /// will return pairwise different values until |index| has risen by more than
    /// {TS::distinct_property_details.size()}.
    #[inline]
    pub unsafe fn distinct_details(index: i32, offset: i32) -> PropertyDetails {
        let size = vector_PropertyDetails::size(distinct_property_details.p()) as i32;
        *vector_PropertyDetails::op_index_const(
            distinct_property_details.p(),
            rt::rem(index.wrapping_add(offset), size) as usize,
        )
    }
}

impl SharedSwissTableTests<CSATestRunner> {
    /// Adds elements at the boundaries of the table, e.g. to buckets 0, 1,
    /// Capacity() - 2, and Capacity() - 1. (But only three of those if the table
    /// can't hold 4 elements without resizing).
    #[inline]
    pub unsafe fn AddAtBoundaries(s: *mut TestSequence<CSATestRunner>) {
        let capacity = (*s).initial_capacity;
        let mut interesting_indices = rt::room!(vector_BigO);
        TestSequence::<CSATestRunner>::boundary_indices(&raw mut interesting_indices, capacity);
        let _interesting_indices = rt::guard(&raw mut interesting_indices);
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(capacity),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
        );
        let mut count: i32 = 0;
        for index in rt::values(
            vector_BigO::begin(&raw mut interesting_indices).__i_,
            vector_BigO::end(&raw mut interesting_indices).__i_,
        ) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"k".as_ptr(), {
                    to_string_u32(t_1.p(), index);
                    t_1.live()
                });
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"v".as_ptr(), {
                    to_string_u32(t_2.p(), index);
                    t_2.live()
                });
            }
            let _value = rt::guard(&raw mut value);
            let details = Self::distinct_details(count, 0);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override =
                    __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(index.wrapping_add(kBigModulus)));
                (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_4a871(s, t_3.live(), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_5.p(), &raw mut value);
                    t_5.live()
                }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details));
            }
        }
        // We didn't want to cause a resize:
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(capacity),
            __Cr_optional_15d95::<u32>::__Cr_new_dfa05(),
            __Cr_optional_15d95::<u32>::__Cr_new_dfa05(),
        );
    }

    /// Adds |count| entries to the table, using their unmodified hashes, of the
    /// form key_i -> (value_i, details_i), where key_i and value_i are build from
    /// appending the actual index (e.g., 0, ...., counts - 1) to |key_prefix| and
    /// |value_prefix|, respectively. The property details are taken from
    /// |distinct_property_details|.
    #[inline]
    pub unsafe fn AddMultiple(
        s: *mut TestSequence<CSATestRunner>,
        count: u32,
        key_prefix: *mut string,
        value_prefix: *mut string,
        details_offset: i32,
    ) {
        for i in 0..count {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_1, string);
                to_string_u32(t_1.p(), i);
                op_add_i8_char_traits_i8_allocator_i8_string_ref(&raw mut key, key_prefix, t_1.live());
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_2, string);
                to_string_u32(t_2.p(), i);
                op_add_i8_char_traits_i8_allocator_i8_string_ref(&raw mut value, value_prefix, t_2.live());
            }
            let _value = rt::guard(&raw mut value);
            let d = Self::distinct_details(i as i32, 0);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_4a871(s, t_3.live(), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_5.p(), &raw mut value);
                    t_5.live()
                }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(d));
            }
        }
    }

    /// Checks that |count| entries exist, as they would have been added by a call
    /// to AddMultiple with the same arguments.
    #[inline]
    pub unsafe fn CheckMultiple(
        s: *mut TestSequence<CSATestRunner>,
        count: u32,
        key_prefix: *mut string,
        value_prefix: *mut string,
        details_offset: i32,
    ) {
        let mut expected_keys = vector_string::new();
        let _expected_keys = rt::guard(&raw mut expected_keys);
        for i in 0..count {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_1, string);
                to_string_u32(t_1.p(), i);
                op_add_i8_char_traits_i8_allocator_i8_string_ref(&raw mut key, key_prefix, t_1.live());
            }
            let _key = rt::guard(&raw mut key);
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut expected_keys, &raw const key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_2, string);
                to_string_u32(t_2.p(), i);
                op_add_i8_char_traits_i8_allocator_i8_string_ref(&raw mut value, value_prefix, t_2.live());
            }
            let _value = rt::guard(&raw mut value);
            let details_index = rt::rem(
                (details_offset as u32).wrapping_add(i) as usize,
                vector_PropertyDetails::size(distinct_property_details.p()),
            ) as i32;
            let d = *vector_PropertyDetails::op_index_const(distinct_property_details.p(), details_index as usize);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__d87d8(s, t_3.live(), *kIndexUnknown.p(), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_5.p(), &raw mut value);
                    t_5.live()
                }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(d));
            }
        }
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckEnumerationOrder_vector_string_ref_c67b3(
            s,
            &raw const expected_keys,
        );
    }

    //
    // Start of actual tests.
    //

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestAllocation_Isolate_ptr_0f5bd(isolate: *mut Isolate) {
        {
            rt::temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_de57c(
                t_1.p(),
                SharedSwissTableTests_TestAllocation_Lambda::<CSATestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_WithAllInterestingInitialCapacities_Isolate_ptr_function_fn_ae1e3(isolate, t_1.live());
        }
    }

    /// Simple test for adding entries. Also uses non-Symbol keys and non-String
    /// values, which is not supported by the higher-level testing infrastructure.
    #[inline]
    pub unsafe fn test_swiss_hash_table_TestSimpleAdd_Isolate_ptr_f71d2(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_2f413(
                t_1.p(),
                SharedSwissTableTests_TestSimpleAdd_Lambda::<CSATestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_ef9b0(
                isolate,
                4,
                t_1.live(),
            );
        }
    }

    /// Simple test for updating existing entries. Also uses non-Symbol keys and
    /// non-String values, which is not supported by the higher-level testing
    /// infrastructure.
    #[inline]
    pub unsafe fn test_swiss_hash_table_TestSimpleUpdate_Isolate_ptr_3e75e(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_d9f93(
                t_1.p(),
                SharedSwissTableTests_TestSimpleUpdate_Lambda::<CSATestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_ef9b0(
                isolate,
                4,
                t_1.live(),
            );
        }
    }

    /// Simple test for deleting existing entries. Also uses non-Symbol keys and
    /// non-String values, which is not supported by the higher-level testing
    /// infrastructure.
    #[inline]
    pub unsafe fn test_swiss_hash_table_TestSimpleDelete_Isolate_ptr_d2959(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_c089b(
                t_1.p(),
                SharedSwissTableTests_TestSimpleDelete_Lambda::<CSATestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_ef9b0(
                isolate,
                4,
                t_1.live(),
            );
        }
    }

    /// Adds entries that occupy the boundaries (first and last
    /// buckets) of the hash table.
    #[inline]
    pub unsafe fn test_swiss_hash_table_TestAddAtBoundaries_Isolate_ptr_57319(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_5408c(
                t_1.p(),
                SharedSwissTableTests_TestAddAtBoundaries_Lambda::<CSATestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_WithAllInterestingInitialCapacities_Isolate_ptr_function_fn_ae1e3(isolate, t_1.live());
        }
    }

    /// Adds entries that occupy the boundaries of the hash table, then updates
    /// their values and property details.
    #[inline]
    pub unsafe fn test_swiss_hash_table_TestUpdateAtBoundaries_Isolate_ptr_05a96(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_46aa1(
                t_1.p(),
                SharedSwissTableTests_TestUpdateAtBoundaries_Lambda::<CSATestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_WithAllInterestingInitialCapacities_Isolate_ptr_function_fn_ae1e3(isolate, t_1.live());
        }
    }

    /// Adds entries that occupy the boundaries of the hash table, then updates
    /// their values and property details.
    #[inline]
    pub unsafe fn test_swiss_hash_table_TestDeleteAtBoundaries_Isolate_ptr_0693a(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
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
                rt::temp!(t_1, __Cr_function_fn_e37d6);
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_cb91a(
                    t_1.p(),
                    SharedSwissTableTests_TestDeleteAtBoundaries_Lambda::<CSATestRunner> {
                        i: &raw mut i,
                        _of: std::marker::PhantomData,
                    },
                );
                TestSequence::<CSATestRunner>::test_swiss_hash_table_WithAllInterestingInitialCapacities_Isolate_ptr_function_fn_ae1e3(isolate, t_1.live());
            }
            i = i.wrapping_add(1);
        }
    }

    /// Adds entries that occupy the boundaries of the hash table, then add
    /// further entries targeting the same buckets.
    #[inline]
    pub unsafe fn test_swiss_hash_table_TestOverwritePresentAtBoundaries_Isolate_ptr_c61c3(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_0ac5e(
                t_1.p(),
                SharedSwissTableTests_TestOverwritePresentAtBoundaries_Lambda::<CSATestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_WithAllInterestingInitialCapacities_Isolate_ptr_function_fn_ae1e3(isolate, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestEmpty_Isolate_ptr_5dfb6(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            let mut t_3 = rt::room!([u32; 1]);
            rt::temp!(t_1, vector_BigO);
            rt::temp!(t_2, __Cr_function_fn_e37d6);
            vector_BigO::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<u32> {
                    __begin_: {
                        t_3 = [0];
                        &raw const t_3
                    } as *const u32,
                    __size_: 1,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_WithInitialCapacities_Isolate_ptr_vector_u32_ref_function_fn_49631(isolate, t_1.live(), {
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_34809(t_2.p(), SharedSwissTableTests_TestEmpty_Lambda_457::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData });
                t_2.live()
            });
        }
        {
            let mut t_6 = rt::room!([u32; 1]);
            rt::temp!(t_4, vector_BigO);
            rt::temp!(t_5, __Cr_function_fn_e37d6);
            vector_BigO::__Cr_ctor_T_494ed(
                t_4.p(),
                initializer_list::<u32> {
                    __begin_: {
                        t_6 = [0];
                        &raw const t_6
                    } as *const u32,
                    __size_: 1,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_WithInitialCapacities_Isolate_ptr_vector_u32_ref_function_fn_49631(isolate, t_4.live(), {
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_4a2db(t_5.p(), SharedSwissTableTests_TestEmpty_Lambda_462::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData });
                t_5.live()
            });
        }
        {
            rt::temp!(t_7, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_3d314(
                t_7.p(),
                SharedSwissTableTests_TestEmpty_Lambda_473::<CSATestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_ef9b0(
                isolate,
                0,
                t_7.live(),
            );
        }
        // Inplace rehashing and shrinking don't have CSA versions.
        if TestSequence::<CSATestRunner>::IsRuntimeTest::<false>() {
            {
                rt::temp!(t_8, __Cr_function_fn_e37d6);
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_914f9(
                    t_8.p(),
                    SharedSwissTableTests_TestEmpty_Lambda_477::<CSATestRunner> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    },
                );
                TestSequence::<CSATestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_ef9b0(isolate, 0, t_8.live());
            }
            {
                rt::temp!(t_9, __Cr_function_fn_e37d6);
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_28b48(
                    t_9.p(),
                    SharedSwissTableTests_TestEmpty_Lambda_483::<CSATestRunner> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    },
                );
                TestSequence::<CSATestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_ef9b0(isolate, 0, t_9.live());
            }
        }
    }

    /// We test that hash tables get resized/rehashed correctly by repeatedly
    /// adding an deleting elements.
    #[inline]
    pub unsafe fn test_swiss_hash_table_TestResize1_Isolate_ptr_a7682(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_cdf01(
                t_1.p(),
                SharedSwissTableTests_TestResize1_Lambda::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_ef9b0(
                isolate,
                0,
                t_1.live(),
            );
        }
    }

    /// Check that we resize exactly when expected.
    #[inline]
    pub unsafe fn test_swiss_hash_table_TestResize2_Isolate_ptr_5572e(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            let mut t_3 = rt::room!([u32; 4]);
            rt::temp!(t_1, vector_BigO);
            rt::temp!(t_2, __Cr_function_fn_e37d6);
            vector_BigO::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<u32> {
                    __begin_: {
                        t_3 = [4, 8, 16, 128];
                        &raw const t_3
                    } as *const u32,
                    __size_: 4,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_WithInitialCapacities_Isolate_ptr_vector_u32_ref_function_fn_49631(isolate, t_1.live(), {
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_066d0(t_2.p(), SharedSwissTableTests_TestResize2_Lambda::<CSATestRunner> { _empty: 0, _of: std::marker::PhantomData });
                t_2.live()
            });
        }
    }

    /// There are certain capacities where we can fill every single bucket of the
    /// table before resizing (i.e., the max load factor is 100% for those
    /// particular configurations. Test that this works as intended.
    #[inline]
    pub unsafe fn test_swiss_hash_table_TestAtFullCapacity_Isolate_ptr_1185d(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        // Determine those capacities, allowing 100% max load factor. We trust
        // MaxUsableCapacity to tell us which capacities that are (e.g., 4 and 8),
        // because we tested that function separately elsewhere.
        let mut capacities_allowing_full_utilization = vector_BigO::new();
        let _capacities_allowing_full_utilization = rt::guard(&raw mut capacities_allowing_full_utilization);
        let mut c = SwissNameDictionary::kInitialCapacity;
        while c <= SwissNameDictionary::kGroupWidth {
            if SwissNameDictionary::MaxUsableCapacity(c) == c {
                vector_BigO::__Cr_push_back_T_7444b(&raw mut capacities_allowing_full_utilization, c);
            }
            c = c.wrapping_mul(2);
        }
        {
            rt::temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_bb47c(
                t_1.p(),
                SharedSwissTableTests_TestAtFullCapacity_Lambda::<CSATestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_WithInitialCapacities_Isolate_ptr_vector_u32_ref_function_fn_49631(isolate, &raw const capacities_allowing_full_utilization, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestEnumerationOrder_Isolate_ptr_341a6(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }

    /// Make sure that keys with colliding H1 and same H2 don't get mixed up.
    #[inline]
    pub unsafe fn test_swiss_hash_table_TestSameH2_Isolate_ptr_0e199(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        let mut i: u32 = 0;
        {
            rt::temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_cae7c(
                t_1.p(),
                SharedSwissTableTests_TestSameH2_Lambda::<CSATestRunner> {
                    i: &raw mut i,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_WithAllInterestingInitialCapacities_Isolate_ptr_function_fn_ae1e3(isolate, t_1.live());
        }
    }

    /// Check that we can delete a key and add it again.
    #[inline]
    pub unsafe fn test_swiss_hash_table_TestReAddSameKey_Isolate_ptr_db6e2(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_f7d7b(
                t_1.p(),
                SharedSwissTableTests_TestReAddSameKey_Lambda::<CSATestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_ef9b0(
                isolate,
                4,
                t_1.live(),
            );
        }
    }

    /// Make sure that we continue probing if there is no match in the first
    /// group and that the quadratic probing for choosing subsequent groups to
    /// probe works as intended.
    #[inline]
    pub unsafe fn test_swiss_hash_table_TestBeyondInitialGroup_Isolate_ptr_221ff(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_0874b(
                t_1.p(),
                SharedSwissTableTests_TestBeyondInitialGroup_Lambda::<CSATestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_ef9b0(
                isolate,
                128,
                t_1.live(),
            );
        }
    }

    /// Check that we correctly "wrap around" when probing the control table. This
    /// means that when we probe a group starting at a bucket such that there are
    /// fewer than kGroupWidth buckets before the end of the control table, we
    /// (logically) continue at bucket 0. Note that actually, we use the copy of
    /// first group at the end of the control table.
    #[inline]
    pub unsafe fn test_swiss_hash_table_TestWrapAround_Isolate_ptr_e170e(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestRehashInplace_Isolate_ptr_0a4af(isolate: *mut Isolate) {
        // This test may fully fill the table and hardly depends on the underlying
        // shape (e.g., meta table structure). Thus not testing overly large
        // capacities.
        rt::local!(capacities_to_test, vector_BigO);
        vector_BigO::__Cr_ctor_T_494ed(
            capacities_to_test,
            initializer_list::<u32> {
                __begin_: &[4u32, 8, 16, 128, 1024] as *const [u32; 5] as *const u32,
                __size_: 5,
            },
        );
        let _capacities_to_test = rt::guard(capacities_to_test);
        if TestSequence::<CSATestRunner>::IsRuntimeTest::<false>() {
            {
                rt::temp!(t_1, __Cr_function_fn_e37d6);
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_b3db6(
                    t_1.p(),
                    SharedSwissTableTests_TestRehashInplace_Lambda::<CSATestRunner> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    },
                );
                TestSequence::<CSATestRunner>::test_swiss_hash_table_WithInitialCapacities_Isolate_ptr_vector_u32_ref_function_fn_49631(isolate, capacities_to_test, t_1.live());
            }
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestShrink_Isolate_ptr_477bc(isolate: *mut Isolate) {
        if TestSequence::<CSATestRunner>::IsRuntimeTest::<false>() {
            {
                rt::temp!(t_1, __Cr_function_fn_e37d6);
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_70eaa(
                    t_1.p(),
                    SharedSwissTableTests_TestShrink_Lambda::<CSATestRunner> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    },
                );
                TestSequence::<CSATestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_ef9b0(isolate, 32, t_1.live());
            }
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestShrinkToInitial_Isolate_ptr_41561(isolate: *mut Isolate) {
        // When shrinking, we never go below SwissNameDictionary::kInitialCapacity.
        if TestSequence::<CSATestRunner>::IsRuntimeTest::<false>() {
            {
                rt::temp!(t_1, __Cr_function_fn_e37d6);
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_02c0b(
                    t_1.p(),
                    SharedSwissTableTests_TestShrinkToInitial_Lambda::<CSATestRunner> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    },
                );
                TestSequence::<CSATestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_ef9b0(isolate, 8, t_1.live());
            }
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestShrinkOnDelete_Isolate_ptr_f8101(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_89235(
                t_1.p(),
                SharedSwissTableTests_TestShrinkOnDelete_Lambda::<CSATestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_ef9b0(
                isolate,
                32,
                t_1.live(),
            );
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestCopy_Isolate_ptr_71beb(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }
}

impl SharedSwissTableTests<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn AddAtBoundaries_TestSequence_RuntimeTestRunner_ref(s: *mut TestSequence<RuntimeTestRunner>) {
        let capacity = (*s).initial_capacity;
        let mut interesting_indices = rt::room!(vector_BigO);
        TestSequence::<RuntimeTestRunner>::boundary_indices(&raw mut interesting_indices, capacity);
        let _interesting_indices = rt::guard(&raw mut interesting_indices);
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(capacity), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0));
        let mut count: i32 = 0;
        for index in rt::values(
            vector_BigO::begin(&raw mut interesting_indices).__i_,
            vector_BigO::end(&raw mut interesting_indices).__i_,
        ) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"k".as_ptr(), {
                    to_string_u32(t_1.p(), index);
                    t_1.live()
                });
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"v".as_ptr(), {
                    to_string_u32(t_2.p(), index);
                    t_2.live()
                });
            }
            let _value = rt::guard(&raw mut value);
            let details = Self::distinct_details(count, 0);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override =
                    __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(index.wrapping_add(kBigModulus)));
                (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_31591(s, t_3.live(), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_5.p(), &raw mut value);
                    t_5.live()
                }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details));
            }
        }
        // We didn't want to cause a resize:
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(capacity), __Cr_optional_15d95::<u32>::__Cr_new_dfa05(), __Cr_optional_15d95::<u32>::__Cr_new_dfa05());
    }

    #[inline]
    pub unsafe fn AddMultiple_TestSequence_RuntimeTestRunner_ref(
        s: *mut TestSequence<RuntimeTestRunner>,
        count: u32,
        key_prefix: *mut string,
        value_prefix: *mut string,
        details_offset: i32,
    ) {
        for i in 0..count {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_1, string);
                to_string_u32(t_1.p(), i);
                op_add_i8_char_traits_i8_allocator_i8_string_ref(&raw mut key, key_prefix, t_1.live());
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_2, string);
                to_string_u32(t_2.p(), i);
                op_add_i8_char_traits_i8_allocator_i8_string_ref(&raw mut value, value_prefix, t_2.live());
            }
            let _value = rt::guard(&raw mut value);
            let d = Self::distinct_details(i as i32, 0);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_31591(s, t_3.live(), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_5.p(), &raw mut value);
                    t_5.live()
                }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(d));
            }
        }
    }

    #[inline]
    pub unsafe fn CheckMultiple_TestSequence_RuntimeTestRunner_ref(
        s: *mut TestSequence<RuntimeTestRunner>,
        count: u32,
        key_prefix: *mut string,
        value_prefix: *mut string,
        details_offset: i32,
    ) {
        let mut expected_keys = vector_string::new();
        let _expected_keys = rt::guard(&raw mut expected_keys);
        for i in 0..count {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_1, string);
                to_string_u32(t_1.p(), i);
                op_add_i8_char_traits_i8_allocator_i8_string_ref(&raw mut key, key_prefix, t_1.live());
            }
            let _key = rt::guard(&raw mut key);
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut expected_keys, &raw const key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_2, string);
                to_string_u32(t_2.p(), i);
                op_add_i8_char_traits_i8_allocator_i8_string_ref(&raw mut value, value_prefix, t_2.live());
            }
            let _value = rt::guard(&raw mut value);
            let details_index = rt::rem(
                (details_offset as u32).wrapping_add(i) as usize,
                vector_PropertyDetails::size(distinct_property_details.p()),
            ) as i32;
            let d = *vector_PropertyDetails::op_index_const(distinct_property_details.p(), details_index as usize);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__4308d(s, t_3.live(), *kIndexUnknown.p(), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_5.p(), &raw mut value);
                    t_5.live()
                }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(d));
            }
        }
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckEnumerationOrder_vector_string_ref_05a9c(
            s,
            &raw const expected_keys,
        );
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestAllocation_Isolate_ptr_02980(isolate: *mut Isolate) {
        {
            rt::temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_1b7e8(
                t_1.p(),
                SharedSwissTableTests_TestAllocation_Lambda::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithAllInterestingInitialCapacities_Isolate_ptr_function_fn_614bf(isolate, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestSimpleAdd_Isolate_ptr_1bf4b(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_a8eca(
                t_1.p(),
                SharedSwissTableTests_TestSimpleAdd_Lambda::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_e9c2b(isolate, 4, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestSimpleUpdate_Isolate_ptr_eedb1(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_68914(
                t_1.p(),
                SharedSwissTableTests_TestSimpleUpdate_Lambda::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_e9c2b(isolate, 4, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestSimpleDelete_Isolate_ptr_826e9(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_f51c6(
                t_1.p(),
                SharedSwissTableTests_TestSimpleDelete_Lambda::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_e9c2b(isolate, 4, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestAddAtBoundaries_Isolate_ptr_ab606(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_d9c9e(
                t_1.p(),
                SharedSwissTableTests_TestAddAtBoundaries_Lambda::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithAllInterestingInitialCapacities_Isolate_ptr_function_fn_614bf(isolate, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestUpdateAtBoundaries_Isolate_ptr_1c3ad(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_fb17f(
                t_1.p(),
                SharedSwissTableTests_TestUpdateAtBoundaries_Lambda::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithAllInterestingInitialCapacities_Isolate_ptr_function_fn_614bf(isolate, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestDeleteAtBoundaries_Isolate_ptr_83565(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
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
                rt::temp!(t_1, __Cr_function_fn_b5f4b);
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_b5dc5(
                    t_1.p(),
                    SharedSwissTableTests_TestDeleteAtBoundaries_Lambda::<RuntimeTestRunner> {
                        i: &raw mut i,
                        _of: std::marker::PhantomData,
                    },
                );
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithAllInterestingInitialCapacities_Isolate_ptr_function_fn_614bf(isolate, t_1.live());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestOverwritePresentAtBoundaries_Isolate_ptr_2e783(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_fbcf2(
                t_1.p(),
                SharedSwissTableTests_TestOverwritePresentAtBoundaries_Lambda::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithAllInterestingInitialCapacities_Isolate_ptr_function_fn_614bf(isolate, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestEmpty_Isolate_ptr_b1880(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            let mut t_3 = rt::room!([u32; 1]);
            rt::temp!(t_1, vector_BigO);
            rt::temp!(t_2, __Cr_function_fn_b5f4b);
            vector_BigO::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<u32> {
                    __begin_: {
                        t_3 = [0];
                        &raw const t_3
                    } as *const u32,
                    __size_: 1,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithInitialCapacities_Isolate_ptr_vector_u32_ref_function_fn_ad24d(isolate, t_1.live(), {
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_a091d(t_2.p(), SharedSwissTableTests_TestEmpty_Lambda_457::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData });
                t_2.live()
            });
        }
        {
            let mut t_6 = rt::room!([u32; 1]);
            rt::temp!(t_4, vector_BigO);
            rt::temp!(t_5, __Cr_function_fn_b5f4b);
            vector_BigO::__Cr_ctor_T_494ed(
                t_4.p(),
                initializer_list::<u32> {
                    __begin_: {
                        t_6 = [0];
                        &raw const t_6
                    } as *const u32,
                    __size_: 1,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithInitialCapacities_Isolate_ptr_vector_u32_ref_function_fn_ad24d(isolate, t_4.live(), {
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_115c6(t_5.p(), SharedSwissTableTests_TestEmpty_Lambda_462::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData });
                t_5.live()
            });
        }
        {
            rt::temp!(t_7, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_ea798(
                t_7.p(),
                SharedSwissTableTests_TestEmpty_Lambda_473::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_e9c2b(isolate, 0, t_7.live());
        }
        // Inplace rehashing and shrinking don't have CSA versions.
        if TestSequence::<RuntimeTestRunner>::IsRuntimeTest::<true>() {
            {
                rt::temp!(t_8, __Cr_function_fn_b5f4b);
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_d44bf(
                    t_8.p(),
                    SharedSwissTableTests_TestEmpty_Lambda_477::<RuntimeTestRunner> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    },
                );
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_e9c2b(isolate, 0, t_8.live());
            }
            {
                rt::temp!(t_9, __Cr_function_fn_b5f4b);
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_f7e9e(
                    t_9.p(),
                    SharedSwissTableTests_TestEmpty_Lambda_483::<RuntimeTestRunner> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    },
                );
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_e9c2b(isolate, 0, t_9.live());
            }
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestResize1_Isolate_ptr_310a6(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_75580(
                t_1.p(),
                SharedSwissTableTests_TestResize1_Lambda::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_e9c2b(isolate, 0, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestResize2_Isolate_ptr_99a12(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            let mut t_3 = rt::room!([u32; 4]);
            rt::temp!(t_1, vector_BigO);
            rt::temp!(t_2, __Cr_function_fn_b5f4b);
            vector_BigO::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<u32> {
                    __begin_: {
                        t_3 = [4, 8, 16, 128];
                        &raw const t_3
                    } as *const u32,
                    __size_: 4,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithInitialCapacities_Isolate_ptr_vector_u32_ref_function_fn_ad24d(isolate, t_1.live(), {
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_1778b(t_2.p(), SharedSwissTableTests_TestResize2_Lambda::<RuntimeTestRunner> { _empty: 0, _of: std::marker::PhantomData });
                t_2.live()
            });
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestAtFullCapacity_Isolate_ptr_59360(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        // Determine those capacities, allowing 100% max load factor. We trust
        // MaxUsableCapacity to tell us which capacities that are (e.g., 4 and 8),
        // because we tested that function separately elsewhere.
        let mut capacities_allowing_full_utilization = vector_BigO::new();
        let _capacities_allowing_full_utilization = rt::guard(&raw mut capacities_allowing_full_utilization);
        let mut c = SwissNameDictionary::kInitialCapacity;
        while c <= SwissNameDictionary::kGroupWidth {
            if SwissNameDictionary::MaxUsableCapacity(c) == c {
                vector_BigO::__Cr_push_back_T_7444b(&raw mut capacities_allowing_full_utilization, c);
            }
            c = c.wrapping_mul(2);
        }
        {
            rt::temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_37e97(
                t_1.p(),
                SharedSwissTableTests_TestAtFullCapacity_Lambda::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithInitialCapacities_Isolate_ptr_vector_u32_ref_function_fn_ad24d(isolate, &raw const capacities_allowing_full_utilization, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestEnumerationOrder_Isolate_ptr_e64a9(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestSameH2_Isolate_ptr_17b8f(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        let mut i: u32 = 0;
        {
            rt::temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_a94f7(
                t_1.p(),
                SharedSwissTableTests_TestSameH2_Lambda::<RuntimeTestRunner> {
                    i: &raw mut i,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithAllInterestingInitialCapacities_Isolate_ptr_function_fn_614bf(isolate, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestReAddSameKey_Isolate_ptr_3c820(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_1fe3f(
                t_1.p(),
                SharedSwissTableTests_TestReAddSameKey_Lambda::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_e9c2b(isolate, 4, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestBeyondInitialGroup_Isolate_ptr_29d29(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_ed7e0(
                t_1.p(),
                SharedSwissTableTests_TestBeyondInitialGroup_Lambda::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_e9c2b(isolate, 128, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestWrapAround_Isolate_ptr_c092e(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestRehashInplace_Isolate_ptr_804a5(isolate: *mut Isolate) {
        // This test may fully fill the table and hardly depends on the underlying
        // shape (e.g., meta table structure). Thus not testing overly large
        // capacities.
        rt::local!(capacities_to_test, vector_BigO);
        vector_BigO::__Cr_ctor_T_494ed(
            capacities_to_test,
            initializer_list::<u32> {
                __begin_: &[4u32, 8, 16, 128, 1024] as *const [u32; 5] as *const u32,
                __size_: 5,
            },
        );
        let _capacities_to_test = rt::guard(capacities_to_test);
        if TestSequence::<RuntimeTestRunner>::IsRuntimeTest::<true>() {
            {
                rt::temp!(t_1, __Cr_function_fn_b5f4b);
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_8919f(
                    t_1.p(),
                    SharedSwissTableTests_TestRehashInplace_Lambda::<RuntimeTestRunner> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    },
                );
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithInitialCapacities_Isolate_ptr_vector_u32_ref_function_fn_ad24d(isolate, capacities_to_test, t_1.live());
            }
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestShrink_Isolate_ptr_0420c(isolate: *mut Isolate) {
        if TestSequence::<RuntimeTestRunner>::IsRuntimeTest::<true>() {
            {
                rt::temp!(t_1, __Cr_function_fn_b5f4b);
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_b1814(
                    t_1.p(),
                    SharedSwissTableTests_TestShrink_Lambda::<RuntimeTestRunner> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    },
                );
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_e9c2b(isolate, 32, t_1.live());
            }
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestShrinkToInitial_Isolate_ptr_e9311(isolate: *mut Isolate) {
        // When shrinking, we never go below SwissNameDictionary::kInitialCapacity.
        if TestSequence::<RuntimeTestRunner>::IsRuntimeTest::<true>() {
            {
                rt::temp!(t_1, __Cr_function_fn_b5f4b);
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_335c7(
                    t_1.p(),
                    SharedSwissTableTests_TestShrinkToInitial_Lambda::<RuntimeTestRunner> {
                        _empty: 0,
                        _of: std::marker::PhantomData,
                    },
                );
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_e9c2b(isolate, 8, t_1.live());
            }
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestShrinkOnDelete_Isolate_ptr_37fd6(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_97bc3(
                t_1.p(),
                SharedSwissTableTests_TestShrinkOnDelete_Lambda::<RuntimeTestRunner> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_e9c2b(isolate, 32, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_TestCopy_Isolate_ptr_6c97a(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestAllocation_Lambda<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestAllocation_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        // The test runner does the allocation automatically.
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd((*s).initial_capacity),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_VerifyHeap_a5610(s);
    }
}

impl SharedSwissTableTests_TestAllocation_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        // The test runner does the allocation automatically.
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd((*s).initial_capacity), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0));
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_VerifyHeap_5077f(s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestSimpleAdd_Lambda<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestSimpleAdd_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        let key1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value1 = Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        );
        let details1 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(4),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckKeyAbsent_DirectHandle_Name_53829(
            s,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_DirectHandle_Name_DirectHandle_Object_PropertyD_a3b6f(
            s,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(value1),
            details1,
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_a1e31(s, DirectHandle::<Name>::new_T_669::<String_>(key1), *kIndexUnknown.p(), __Cr_optional_15d95::<Handle<Object>>::__Cr_new_T_389_13119::<String_>(value1), __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details1));
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(4),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(1),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
        );
        let key2 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(
            Isolate::factory((*s).isolate),
            allocation_type::kOld,
        ));
        let value2 = handle_Smi(Smi::FromInt(123), (*s).isolate);
        let details2 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckKeyAbsent_DirectHandle_Name_53829(
            s,
            DirectHandle::<Name>::new_T_669::<Symbol>(key2),
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_DirectHandle_Name_DirectHandle_Object_PropertyD_a3b6f(
            s,
            DirectHandle::<Name>::new_T_669::<Symbol>(key2),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(value2),
            details2,
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_a1e31(s, DirectHandle::<Name>::new_T_669::<Symbol>(key2), *kIndexUnknown.p(), __Cr_optional_15d95::<Handle<Object>>::__Cr_new_T_389_13119::<Smi>(value2), __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details2));
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(4),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(2),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
        );
    }
}

impl SharedSwissTableTests_TestSimpleAdd_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        let key1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value1 = Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        );
        let details1 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(4), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0));
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckKeyAbsent_DirectHandle_Name_9a693(
            s,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
        );
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_DirectHandle_Name_DirectHandle_Object_PropertyD_f2191(s, DirectHandle::<Name>::new_T_669::<String_>(key1), DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(value1), details1);
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_8684b(s, DirectHandle::<Name>::new_T_669::<String_>(key1), *kIndexUnknown.p(), __Cr_optional_15d95::<Handle<Object>>::__Cr_new_T_389_13119::<String_>(value1), __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details1));
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(4), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(1), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0));
        let key2 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(
            Isolate::factory((*s).isolate),
            allocation_type::kOld,
        ));
        let value2 = handle_Smi(Smi::FromInt(123), (*s).isolate);
        let details2 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckKeyAbsent_DirectHandle_Name_9a693(
            s,
            DirectHandle::<Name>::new_T_669::<Symbol>(key2),
        );
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_DirectHandle_Name_DirectHandle_Object_PropertyD_f2191(s, DirectHandle::<Name>::new_T_669::<Symbol>(key2), DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(value2), details2);
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_8684b(s, DirectHandle::<Name>::new_T_669::<Symbol>(key2), *kIndexUnknown.p(), __Cr_optional_15d95::<Handle<Object>>::__Cr_new_T_389_13119::<Smi>(value2), __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details2));
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(4), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(2), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestSimpleUpdate_Lambda<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestSimpleUpdate_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        let key1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let details1 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_DirectHandle_Name_DirectHandle_Object_PropertyD_a3b6f(
            s,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
            DirectHandle::<Object>::new_T_669::<String_>(value1),
            details1,
        );
        let key2 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(
            Isolate::factory((*s).isolate),
            allocation_type::kOld,
        ));
        let value2 = handle_Smi(Smi::FromInt(123), (*s).isolate);
        let details2 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_DirectHandle_Name_DirectHandle_Object_PropertyD_a3b6f(
            s,
            DirectHandle::<Name>::new_T_669::<Symbol>(key2),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(value2),
            details2,
        );
        // Until here same operations as in Test "Add".

        let value1_updated = handle_Smi(Smi::FromInt(456), (*s).isolate);
        let value2_updated = Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"updated".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        );
        let details1_updated = details2;
        let details2_updated = details1;
        TestSequence::<CSATestRunner>::test_swiss_hash_table_UpdateByKey_DirectHandle_Name_DirectHandle_Object_PropertyD_c76bc(s, DirectHandle::<Name>::new_T_669::<String_>(key1), DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(value1_updated), details1_updated);
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_a1e31(s, DirectHandle::<Name>::new_T_669::<String_>(key1), *kIndexUnknown.p(), __Cr_optional_15d95::<Handle<Object>>::__Cr_new_T_389_13119::<Smi>(value1_updated), __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details1_updated));
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_a1e31(s, DirectHandle::<Name>::new_T_669::<Symbol>(key2), *kIndexUnknown.p(), __Cr_optional_15d95::<Handle<Object>>::__Cr_new_T_389_13119::<Smi>(value2), __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details2));
        TestSequence::<CSATestRunner>::test_swiss_hash_table_UpdateByKey_DirectHandle_Name_DirectHandle_Object_PropertyD_c76bc(s, DirectHandle::<Name>::new_T_669::<Symbol>(key2), DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(value2_updated), details2_updated);
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_a1e31(s, DirectHandle::<Name>::new_T_669::<String_>(key1), *kIndexUnknown.p(), __Cr_optional_15d95::<Handle<Object>>::__Cr_new_T_389_13119::<Smi>(value1_updated), __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details1_updated));
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_a1e31(s, DirectHandle::<Name>::new_T_669::<Symbol>(key2), *kIndexUnknown.p(), __Cr_optional_15d95::<Handle<Object>>::__Cr_new_T_389_13119::<String_>(value2_updated), __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details2_updated));
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(4),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(2),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
        );
    }
}

impl SharedSwissTableTests_TestSimpleUpdate_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        let key1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let details1 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_DirectHandle_Name_DirectHandle_Object_PropertyD_f2191(s, DirectHandle::<Name>::new_T_669::<String_>(key1), DirectHandle::<Object>::new_T_669::<String_>(value1), details1);
        let key2 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(
            Isolate::factory((*s).isolate),
            allocation_type::kOld,
        ));
        let value2 = handle_Smi(Smi::FromInt(123), (*s).isolate);
        let details2 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_DirectHandle_Name_DirectHandle_Object_PropertyD_f2191(s, DirectHandle::<Name>::new_T_669::<Symbol>(key2), DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(value2), details2);
        // Until here same operations as in Test "Add".

        let value1_updated = handle_Smi(Smi::FromInt(456), (*s).isolate);
        let value2_updated = Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"updated".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        );
        let details1_updated = details2;
        let details2_updated = details1;
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_UpdateByKey_DirectHandle_Name_DirectHandle_Object_PropertyD_41bc2(s, DirectHandle::<Name>::new_T_669::<String_>(key1), DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(value1_updated), details1_updated);
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_8684b(s, DirectHandle::<Name>::new_T_669::<String_>(key1), *kIndexUnknown.p(), __Cr_optional_15d95::<Handle<Object>>::__Cr_new_T_389_13119::<Smi>(value1_updated), __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details1_updated));
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_8684b(s, DirectHandle::<Name>::new_T_669::<Symbol>(key2), *kIndexUnknown.p(), __Cr_optional_15d95::<Handle<Object>>::__Cr_new_T_389_13119::<Smi>(value2), __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details2));
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_UpdateByKey_DirectHandle_Name_DirectHandle_Object_PropertyD_41bc2(s, DirectHandle::<Name>::new_T_669::<Symbol>(key2), DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(value2_updated), details2_updated);
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_8684b(s, DirectHandle::<Name>::new_T_669::<String_>(key1), *kIndexUnknown.p(), __Cr_optional_15d95::<Handle<Object>>::__Cr_new_T_389_13119::<Smi>(value1_updated), __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details1_updated));
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_8684b(s, DirectHandle::<Name>::new_T_669::<Symbol>(key2), *kIndexUnknown.p(), __Cr_optional_15d95::<Handle<Object>>::__Cr_new_T_389_13119::<String_>(value2_updated), __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details2_updated));
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(4), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(2), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestSimpleDelete_Lambda<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestSimpleDelete_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        let key1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let details1 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_DirectHandle_Name_DirectHandle_Object_PropertyD_a3b6f(
            s,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
            DirectHandle::<Object>::new_T_669::<String_>(value1),
            details1,
        );
        let key2 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(
            Isolate::factory((*s).isolate),
            allocation_type::kOld,
        ));
        let value2 = handle_Smi(Smi::FromInt(123), (*s).isolate);
        let details2 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_DirectHandle_Name_DirectHandle_Object_PropertyD_a3b6f(
            s,
            DirectHandle::<Name>::new_T_669::<Symbol>(key2),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(value2),
            details2,
        );
        // Until here same operations as in Test "Add".

        TestSequence::<CSATestRunner>::test_swiss_hash_table_DeleteByKey_DirectHandle_Name_424b2(
            s,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckKeyAbsent_DirectHandle_Name_53829(
            s,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_a1e31(s, DirectHandle::<Name>::new_T_669::<Symbol>(key2), *kIndexUnknown.p(), __Cr_optional_15d95::<Handle<Object>>::__Cr_new_T_389_13119::<Smi>(value2), __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details2));
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(4),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(1),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(1),
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_DeleteByKey_DirectHandle_Name_424b2(
            s,
            DirectHandle::<Name>::new_T_669::<Symbol>(key2),
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckKeyAbsent_DirectHandle_Name_53829(
            s,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckKeyAbsent_DirectHandle_Name_53829(
            s,
            DirectHandle::<Name>::new_T_669::<Symbol>(key2),
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(4),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
        );
    }
}

impl SharedSwissTableTests_TestSimpleDelete_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        let key1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let details1 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_DirectHandle_Name_DirectHandle_Object_PropertyD_f2191(s, DirectHandle::<Name>::new_T_669::<String_>(key1), DirectHandle::<Object>::new_T_669::<String_>(value1), details1);
        let key2 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(
            Isolate::factory((*s).isolate),
            allocation_type::kOld,
        ));
        let value2 = handle_Smi(Smi::FromInt(123), (*s).isolate);
        let details2 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_DirectHandle_Name_DirectHandle_Object_PropertyD_f2191(s, DirectHandle::<Name>::new_T_669::<Symbol>(key2), DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(value2), details2);
        // Until here same operations as in Test "Add".

        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_DeleteByKey_DirectHandle_Name_bebe7(
            s,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
        );
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckKeyAbsent_DirectHandle_Name_9a693(
            s,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
        );
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_8684b(s, DirectHandle::<Name>::new_T_669::<Symbol>(key2), *kIndexUnknown.p(), __Cr_optional_15d95::<Handle<Object>>::__Cr_new_T_389_13119::<Smi>(value2), __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details2));
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(4), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(1), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(1));
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_DeleteByKey_DirectHandle_Name_bebe7(
            s,
            DirectHandle::<Name>::new_T_669::<Symbol>(key2),
        );
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckKeyAbsent_DirectHandle_Name_9a693(
            s,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
        );
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckKeyAbsent_DirectHandle_Name_9a693(
            s,
            DirectHandle::<Name>::new_T_669::<Symbol>(key2),
        );
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(4), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestAddAtBoundaries_Lambda<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestAddAtBoundaries_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        SharedSwissTableTests::<CSATestRunner>::AddAtBoundaries(s);
        let capacity = (*s).initial_capacity;
        let mut boundary_indices = rt::room!(vector_BigO);
        TestSequence::<CSATestRunner>::boundary_indices(&raw mut boundary_indices, capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let size = vector_BigO::size(&raw const boundary_indices) as u32;
        let mut count: i32 = 0;
        for index in rt::values(
            vector_BigO::begin(&raw mut boundary_indices).__i_,
            vector_BigO::end(&raw mut boundary_indices).__i_,
        ) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"k".as_ptr(), {
                    to_string_u32(t_1.p(), index);
                    t_1.live()
                });
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"v".as_ptr(), {
                    to_string_u32(t_2.p(), index);
                    t_2.live()
                });
            }
            let _value = rt::guard(&raw mut value);
            let details = SharedSwissTableTests::<CSATestRunner>::distinct_details(count, 0);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override =
                    __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(index.wrapping_add(kBigModulus)));
                (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__d87d8(s, t_3.live(), __Cr_optional_15d95::<InternalIndex>::__Cr_new_T_389_124fd(InternalIndex::new(index as usize)), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_5.p(), &raw mut value);
                    t_5.live()
                }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details));
            }
        }
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(capacity),
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(size),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
        );
    }
}

impl SharedSwissTableTests_TestAddAtBoundaries_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        SharedSwissTableTests::<RuntimeTestRunner>::AddAtBoundaries_TestSequence_RuntimeTestRunner_ref(s);
        let capacity = (*s).initial_capacity;
        let mut boundary_indices = rt::room!(vector_BigO);
        TestSequence::<RuntimeTestRunner>::boundary_indices(&raw mut boundary_indices, capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let size = vector_BigO::size(&raw const boundary_indices) as u32;
        let mut count: i32 = 0;
        for index in rt::values(
            vector_BigO::begin(&raw mut boundary_indices).__i_,
            vector_BigO::end(&raw mut boundary_indices).__i_,
        ) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"k".as_ptr(), {
                    to_string_u32(t_1.p(), index);
                    t_1.live()
                });
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"v".as_ptr(), {
                    to_string_u32(t_2.p(), index);
                    t_2.live()
                });
            }
            let _value = rt::guard(&raw mut value);
            let details = SharedSwissTableTests::<RuntimeTestRunner>::distinct_details(count, 0);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override =
                    __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(index.wrapping_add(kBigModulus)));
                (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__4308d(s, t_3.live(), __Cr_optional_15d95::<InternalIndex>::__Cr_new_T_389_124fd(InternalIndex::new(index as usize)), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_5.p(), &raw mut value);
                    t_5.live()
                }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details));
            }
        }
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(capacity), __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(size), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestUpdateAtBoundaries_Lambda<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestUpdateAtBoundaries_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        SharedSwissTableTests::<CSATestRunner>::AddAtBoundaries(s);
        let capacity = (*s).initial_capacity;
        let mut boundary_indices = rt::room!(vector_BigO);
        TestSequence::<CSATestRunner>::boundary_indices(&raw mut boundary_indices, capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let size = vector_BigO::size(&raw const boundary_indices) as i32;
        let mut count: i32 = 0;
        for index in rt::values(
            vector_BigO::begin(&raw mut boundary_indices).__i_,
            vector_BigO::end(&raw mut boundary_indices).__i_,
        ) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"k".as_ptr(), {
                    to_string_u32(t_1.p(), index);
                    t_1.live()
                });
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"newv".as_ptr(), {
                    to_string_u32(t_2.p(), index);
                    t_2.live()
                });
            }
            let _value = rt::guard(&raw mut value);
            // setting offset means getting other PropertyDetails than before
            let details = SharedSwissTableTests::<CSATestRunner>::distinct_details(count, size);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, string);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override =
                    __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(index.wrapping_add(kBigModulus)));
                (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<CSATestRunner>::test_swiss_hash_table_UpdateByKey_Key_ref_string_PropertyDetails_bd3a9(
                    s,
                    t_3.live(),
                    {
                        string::__Cr_ctor_string_ref_366d5(t_5.p(), &raw const value);
                        t_5.live()
                    },
                    details,
                );
            }
        }
        count = 0;
        for index in rt::values(
            vector_BigO::begin(&raw mut boundary_indices).__i_,
            vector_BigO::end(&raw mut boundary_indices).__i_,
        ) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_6, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"k".as_ptr(), {
                    to_string_u32(t_6.p(), index);
                    t_6.live()
                });
            }
            let _key_2 = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_7, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"newv".as_ptr(), {
                    to_string_u32(t_7.p(), index);
                    t_7.live()
                });
            }
            let _value_2 = rt::guard(&raw mut value);
            let details = SharedSwissTableTests::<CSATestRunner>::distinct_details(count, size);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_8, Key);
                rt::temp!(t_10, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_9 = t_8.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_9).str_, &raw const key);
                (*v_9).h1_override =
                    __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(index.wrapping_add(kBigModulus)));
                (*v_9).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__d87d8(s, t_8.live(), __Cr_optional_15d95::<InternalIndex>::__Cr_new_T_389_124fd(InternalIndex::new(index as usize)), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_10.p(), &raw mut value);
                    t_10.live()
                }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details));
            }
        }
    }
}

impl SharedSwissTableTests_TestUpdateAtBoundaries_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        SharedSwissTableTests::<RuntimeTestRunner>::AddAtBoundaries_TestSequence_RuntimeTestRunner_ref(s);
        let capacity = (*s).initial_capacity;
        let mut boundary_indices = rt::room!(vector_BigO);
        TestSequence::<RuntimeTestRunner>::boundary_indices(&raw mut boundary_indices, capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let size = vector_BigO::size(&raw const boundary_indices) as i32;
        let mut count: i32 = 0;
        for index in rt::values(
            vector_BigO::begin(&raw mut boundary_indices).__i_,
            vector_BigO::end(&raw mut boundary_indices).__i_,
        ) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"k".as_ptr(), {
                    to_string_u32(t_1.p(), index);
                    t_1.live()
                });
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"newv".as_ptr(), {
                    to_string_u32(t_2.p(), index);
                    t_2.live()
                });
            }
            let _value = rt::guard(&raw mut value);
            // setting offset means getting other PropertyDetails than before
            let details = SharedSwissTableTests::<RuntimeTestRunner>::distinct_details(count, size);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, string);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override =
                    __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(index.wrapping_add(kBigModulus)));
                (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_UpdateByKey_Key_ref_string_PropertyDetails_66f10(s, t_3.live(), {
                    string::__Cr_ctor_string_ref_366d5(t_5.p(), &raw const value);
                    t_5.live()
                }, details);
            }
        }
        count = 0;
        for index in rt::values(
            vector_BigO::begin(&raw mut boundary_indices).__i_,
            vector_BigO::end(&raw mut boundary_indices).__i_,
        ) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_6, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"k".as_ptr(), {
                    to_string_u32(t_6.p(), index);
                    t_6.live()
                });
            }
            let _key_2 = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_7, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"newv".as_ptr(), {
                    to_string_u32(t_7.p(), index);
                    t_7.live()
                });
            }
            let _value_2 = rt::guard(&raw mut value);
            let details = SharedSwissTableTests::<RuntimeTestRunner>::distinct_details(count, size);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_8, Key);
                rt::temp!(t_10, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_9 = t_8.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_9).str_, &raw const key);
                (*v_9).h1_override =
                    __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(index.wrapping_add(kBigModulus)));
                (*v_9).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__4308d(s, t_8.live(), __Cr_optional_15d95::<InternalIndex>::__Cr_new_T_389_124fd(InternalIndex::new(index as usize)), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_10.p(), &raw mut value);
                    t_10.live()
                }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(details));
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestDeleteAtBoundaries_Lambda<TestRunner> {
    pub i: *mut u32,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestDeleteAtBoundaries_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        let mut boundary_indices = rt::room!(vector_BigO);
        TestSequence::<CSATestRunner>::boundary_indices(&raw mut boundary_indices, (*s).initial_capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let number_of_entries = vector_BigO::size(&raw const boundary_indices) as u32;
        if *(*this).i >= number_of_entries {
            // Nothing to do.
            return;
        }
        SharedSwissTableTests::<CSATestRunner>::AddAtBoundaries(s);
        let entry_to_delete = *vector_BigO::op_index(&raw mut boundary_indices, *(*this).i as usize);
        let h1 = entry_to_delete.wrapping_add(kBigModulus);
        // We know that the key in question was added at bucket
        // |entry_to_delete| by AddAtBoundaries.
        let mut key = rt::room!(Key);
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key.str_, c"k".as_ptr(), {
                to_string_u32(t_1.p(), entry_to_delete);
                t_1.live()
            });
            key.h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
            key.h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
        }
        let _key = rt::guard(&raw mut key);
        TestSequence::<CSATestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_e1f93(s, &raw const key);
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckKeyAbsent_Key_ref_53fce(s, &raw const key);
        // Account for the fact that a shrink-on-delete may have happened.
        let expected_capacity: u32 = if number_of_entries.wrapping_sub(1) < (*s).initial_capacity / 4 {
            (*s).initial_capacity / 2
        } else {
            (*s).initial_capacity
        };
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(expected_capacity),
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(number_of_entries.wrapping_sub(1)),
            __Cr_optional_15d95::<u32>::__Cr_new_dfa05(),
        );
    }
}

impl SharedSwissTableTests_TestDeleteAtBoundaries_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        let mut boundary_indices = rt::room!(vector_BigO);
        TestSequence::<RuntimeTestRunner>::boundary_indices(&raw mut boundary_indices, (*s).initial_capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let number_of_entries = vector_BigO::size(&raw const boundary_indices) as u32;
        if *(*this).i >= number_of_entries {
            // Nothing to do.
            return;
        }
        SharedSwissTableTests::<RuntimeTestRunner>::AddAtBoundaries_TestSequence_RuntimeTestRunner_ref(s);
        let entry_to_delete = *vector_BigO::op_index(&raw mut boundary_indices, *(*this).i as usize);
        let h1 = entry_to_delete.wrapping_add(kBigModulus);
        // We know that the key in question was added at bucket
        // |entry_to_delete| by AddAtBoundaries.
        let mut key = rt::room!(Key);
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key.str_, c"k".as_ptr(), {
                to_string_u32(t_1.p(), entry_to_delete);
                t_1.live()
            });
            key.h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
            key.h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
        }
        let _key = rt::guard(&raw mut key);
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_c6263(s, &raw const key);
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckKeyAbsent_Key_ref_750d3(s, &raw const key);
        // Account for the fact that a shrink-on-delete may have happened.
        let expected_capacity: u32 = if number_of_entries.wrapping_sub(1) < (*s).initial_capacity / 4 {
            (*s).initial_capacity / 2
        } else {
            (*s).initial_capacity
        };
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(expected_capacity), __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(number_of_entries.wrapping_sub(1)), __Cr_optional_15d95::<u32>::__Cr_new_dfa05());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestOverwritePresentAtBoundaries_Lambda<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestOverwritePresentAtBoundaries_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        SharedSwissTableTests::<CSATestRunner>::AddAtBoundaries(s);
        let capacity = (*s).initial_capacity;
        let mut boundary_indices = rt::room!(vector_BigO);
        TestSequence::<CSATestRunner>::boundary_indices(&raw mut boundary_indices, capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let mut keys = vector_string::new();
        let _keys = rt::guard(&raw mut keys);
        let mut values = vector_string::new();
        let _values = rt::guard(&raw mut values);
        let mut details = vector_PropertyDetails::new();
        let _details = rt::guard(&raw mut details);
        let mut count: i32 = 0;
        for index in rt::values(
            vector_BigO::begin(&raw mut boundary_indices).__i_,
            vector_BigO::end(&raw mut boundary_indices).__i_,
        ) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"additional_k".as_ptr(), {
                    to_string_u32(t_1.p(), index);
                    t_1.live()
                });
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"additional_v".as_ptr(), {
                    to_string_u32(t_2.p(), index);
                    t_2.live()
                });
            }
            let _value = rt::guard(&raw mut value);
            let d = SharedSwissTableTests::<CSATestRunner>::distinct_details(count, 0);
            count = count.wrapping_add(1);
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut keys, &raw const key);
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut values, &raw const value);
            vector_PropertyDetails::__Cr_push_back_T_7444b(&raw mut details, d);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override =
                    __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(index.wrapping_add(kBigModulus)));
                (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_4a871(s, t_3.live(), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_5.p(), &raw mut value);
                    t_5.live()
                }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(d));
            }
        }
        count = 0;
        for entry in rt::values(
            vector_BigO::begin(&raw mut boundary_indices).__i_,
            vector_BigO::end(&raw mut boundary_indices).__i_,
        ) {
            rt::local!(key, string);
            string::__Cr_ctor_string_ref_366d5(key, vector_string::op_index(&raw mut keys, count as usize));
            let _key_2 = rt::guard(key);
            rt::local!(value, string);
            string::__Cr_ctor_string_ref_366d5(value, vector_string::op_index(&raw mut values, count as usize));
            let _value_2 = rt::guard(value);
            let d = *vector_PropertyDetails::op_index(&raw mut details, count as usize);
            // We don't know the indices where the new entries will land.
            {
                rt::temp!(t_6, Key);
                rt::temp!(t_8, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_7 = t_6.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_7).str_, key);
                (*v_7).h1_override =
                    __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(entry.wrapping_add(kBigModulus)));
                (*v_7).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__d87d8(s, t_6.live(), __Cr_optional_15d95::<InternalIndex>::__Cr_new_0c043(), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_8.p(), value);
                    t_8.live()
                }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(d));
            }
            count = count.wrapping_add(1);
        }
        // The entries added by AddAtBoundaries must also still be there, at their
        // original indices.
        count = 0;
        for index in rt::values(
            vector_BigO::begin(&raw mut boundary_indices).__i_,
            vector_BigO::end(&raw mut boundary_indices).__i_,
        ) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_9, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"k".as_ptr(), {
                    to_string_u32(t_9.p(), index);
                    t_9.live()
                });
            }
            let _key_3 = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_10, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"v".as_ptr(), {
                    to_string_u32(t_10.p(), index);
                    t_10.live()
                });
            }
            let _value_3 = rt::guard(&raw mut value);
            let detail =
                *vector_PropertyDetails::__Cr_at_usize_const_2bde3(distinct_property_details.p(), count as usize);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_11, Key);
                rt::temp!(t_13, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_12 = t_11.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_12).str_, &raw const key);
                (*v_12).h1_override =
                    __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(index.wrapping_add(kBigModulus)));
                (*v_12).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__d87d8(s, t_11.live(), __Cr_optional_15d95::<InternalIndex>::__Cr_new_T_389_124fd(InternalIndex::new(index as usize)), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_13.p(), &raw mut value);
                    t_13.live()
                }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(detail));
            }
        }
    }
}

impl SharedSwissTableTests_TestOverwritePresentAtBoundaries_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        SharedSwissTableTests::<RuntimeTestRunner>::AddAtBoundaries_TestSequence_RuntimeTestRunner_ref(s);
        let capacity = (*s).initial_capacity;
        let mut boundary_indices = rt::room!(vector_BigO);
        TestSequence::<RuntimeTestRunner>::boundary_indices(&raw mut boundary_indices, capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let mut keys = vector_string::new();
        let _keys = rt::guard(&raw mut keys);
        let mut values = vector_string::new();
        let _values = rt::guard(&raw mut values);
        let mut details = vector_PropertyDetails::new();
        let _details = rt::guard(&raw mut details);
        let mut count: i32 = 0;
        for index in rt::values(
            vector_BigO::begin(&raw mut boundary_indices).__i_,
            vector_BigO::end(&raw mut boundary_indices).__i_,
        ) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"additional_k".as_ptr(), {
                    to_string_u32(t_1.p(), index);
                    t_1.live()
                });
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"additional_v".as_ptr(), {
                    to_string_u32(t_2.p(), index);
                    t_2.live()
                });
            }
            let _value = rt::guard(&raw mut value);
            let d = SharedSwissTableTests::<RuntimeTestRunner>::distinct_details(count, 0);
            count = count.wrapping_add(1);
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut keys, &raw const key);
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut values, &raw const value);
            vector_PropertyDetails::__Cr_push_back_T_7444b(&raw mut details, d);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override =
                    __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(index.wrapping_add(kBigModulus)));
                (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_31591(s, t_3.live(), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_5.p(), &raw mut value);
                    t_5.live()
                }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(d));
            }
        }
        count = 0;
        for entry in rt::values(
            vector_BigO::begin(&raw mut boundary_indices).__i_,
            vector_BigO::end(&raw mut boundary_indices).__i_,
        ) {
            rt::local!(key, string);
            string::__Cr_ctor_string_ref_366d5(key, vector_string::op_index(&raw mut keys, count as usize));
            let _key_2 = rt::guard(key);
            rt::local!(value, string);
            string::__Cr_ctor_string_ref_366d5(value, vector_string::op_index(&raw mut values, count as usize));
            let _value_2 = rt::guard(value);
            let d = *vector_PropertyDetails::op_index(&raw mut details, count as usize);
            // We don't know the indices where the new entries will land.
            {
                rt::temp!(t_6, Key);
                rt::temp!(t_8, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_7 = t_6.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_7).str_, key);
                (*v_7).h1_override =
                    __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(entry.wrapping_add(kBigModulus)));
                (*v_7).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__4308d(s, t_6.live(), __Cr_optional_15d95::<InternalIndex>::__Cr_new_0c043(), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_8.p(), value);
                    t_8.live()
                }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(d));
            }
            count = count.wrapping_add(1);
        }
        // The entries added by AddAtBoundaries must also still be there, at their
        // original indices.
        count = 0;
        for index in rt::values(
            vector_BigO::begin(&raw mut boundary_indices).__i_,
            vector_BigO::end(&raw mut boundary_indices).__i_,
        ) {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_9, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"k".as_ptr(), {
                    to_string_u32(t_9.p(), index);
                    t_9.live()
                });
            }
            let _key_3 = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_10, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"v".as_ptr(), {
                    to_string_u32(t_10.p(), index);
                    t_10.live()
                });
            }
            let _value_3 = rt::guard(&raw mut value);
            let detail =
                *vector_PropertyDetails::__Cr_at_usize_const_2bde3(distinct_property_details.p(), count as usize);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_11, Key);
                rt::temp!(t_13, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_12 = t_11.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_12).str_, &raw const key);
                (*v_12).h1_override =
                    __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(index.wrapping_add(kBigModulus)));
                (*v_12).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__4308d(s, t_11.live(), __Cr_optional_15d95::<InternalIndex>::__Cr_new_T_389_124fd(InternalIndex::new(index as usize)), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_13.p(), &raw mut value);
                    t_13.live()
                }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(detail));
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestEmpty_Lambda_457<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestEmpty_Lambda_457<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        // FindEntry on empty table succeeds.
        {
            rt::temp!(t_1, Key);
            let v_2 = t_1.p();
            string::ctor_0(&raw mut (*v_2).str_, c"some non-existing key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_2).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_2).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckKeyAbsent_Key_ref_53fce(s, t_1.live());
        }
    }
}

impl SharedSwissTableTests_TestEmpty_Lambda_457<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        // FindEntry on empty table succeeds.
        {
            rt::temp!(t_1, Key);
            let v_2 = t_1.p();
            string::ctor_0(&raw mut (*v_2).str_, c"some non-existing key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_2).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_2).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckKeyAbsent_Key_ref_750d3(s, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestEmpty_Lambda_462<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestEmpty_Lambda_462<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        let d = PropertyDetails::Empty(property_cell_type::kNoCell);
        // Adding to empty table causes resize.
        {
            rt::temp!(t_1, Key);
            rt::temp!(t_3, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_2 = t_1.p();
            string::ctor_0(&raw mut (*v_2).str_, c"some key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_2).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_2).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_4a871(s, t_1.live(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<11>(t_3.p(), c"some value".as_ptr() as *const [i8; 11]);
                t_3.live()
            }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(d));
        }
        {
            rt::temp!(t_4, Key);
            rt::temp!(t_6, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_5 = t_4.p();
            string::ctor_0(&raw mut (*v_5).str_, c"some key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_5).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_5).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__d87d8(s, t_4.live(), *kIndexUnknown.p(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<11>(t_6.p(), c"some value".as_ptr() as *const [i8; 11]);
                t_6.live()
            }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(d));
        }
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SwissNameDictionary::kInitialCapacity),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(1),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
        );
    }
}

impl SharedSwissTableTests_TestEmpty_Lambda_462<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        let d = PropertyDetails::Empty(property_cell_type::kNoCell);
        // Adding to empty table causes resize.
        {
            rt::temp!(t_1, Key);
            rt::temp!(t_3, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_2 = t_1.p();
            string::ctor_0(&raw mut (*v_2).str_, c"some key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_2).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_2).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_31591(s, t_1.live(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<11>(t_3.p(), c"some value".as_ptr() as *const [i8; 11]);
                t_3.live()
            }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(d));
        }
        {
            rt::temp!(t_4, Key);
            rt::temp!(t_6, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_5 = t_4.p();
            string::ctor_0(&raw mut (*v_5).str_, c"some key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_5).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_5).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__4308d(s, t_4.live(), *kIndexUnknown.p(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<11>(t_6.p(), c"some value".as_ptr() as *const [i8; 11]);
                t_6.live()
            }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(d));
        }
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SwissNameDictionary::kInitialCapacity), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(1), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestEmpty_Lambda_473<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestEmpty_Lambda_473<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckEnumerationOrder_vector_string_ref_c67b3(
            s,
            &rt::scoped(vector_string::new()).0,
        );
    }
}

impl SharedSwissTableTests_TestEmpty_Lambda_473<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckEnumerationOrder_vector_string_ref_05a9c(
            s,
            &rt::scoped(vector_string::new()).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestEmpty_Lambda_477<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestEmpty_Lambda_477<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        TestSequence::<CSATestRunner>::test_swiss_hash_table_RehashInplace_b6796(s);
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_VerifyHeap_a5610(s);
    }
}

impl SharedSwissTableTests_TestEmpty_Lambda_477<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_RehashInplace_9bb69(s);
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0));
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_VerifyHeap_5077f(s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestEmpty_Lambda_483<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestEmpty_Lambda_483<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        TestSequence::<CSATestRunner>::test_swiss_hash_table_Shrink_30680(s);
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
        );
        TestSequence::<CSATestRunner>::test_swiss_hash_table_VerifyHeap_a5610(s);
    }
}

impl SharedSwissTableTests_TestEmpty_Lambda_483<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Shrink_02de1(s);
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0));
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_VerifyHeap_5077f(s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestResize1_Lambda<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestResize1_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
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
                    rt::temp!(t_1, string);
                    op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"key".as_ptr(), {
                        to_string_i32(t_1.p(), offset.wrapping_add(i));
                        t_1.live()
                    });
                }
                let _key = rt::guard(&raw mut key);
                let mut value = rt::room!(string);
                {
                    rt::temp!(t_2, string);
                    op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"value".as_ptr(), {
                        to_string_i32(t_2.p(), offset.wrapping_add(i));
                        t_2.live()
                    });
                }
                let _value = rt::guard(&raw mut value);
                {
                    rt::temp!(t_3, Key);
                    rt::temp!(t_5, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                    let v_4 = t_3.p();
                    string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                    (*v_4).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                    (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                    TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_4a871(s, t_3.live(), {
                        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_5.p(), &raw mut value);
                        t_5.live()
                    }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(SharedSwissTableTests::<CSATestRunner>::distinct_details(i, offset)));
                }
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
                        rt::temp!(t_6, string);
                        op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"key".as_ptr(), {
                            to_string_i32(t_6.p(), offset.wrapping_add(i));
                            t_6.live()
                        });
                    }
                    let _key_2 = rt::guard(&raw mut key);
                    {
                        rt::temp!(t_7, Key);
                        let v_8 = t_7.p();
                        string::__Cr_ctor_string_ref_366d5(&raw mut (*v_8).str_, &raw const key);
                        (*v_8).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                        (*v_8).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                        TestSequence::<CSATestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_e1f93(s, t_7.live());
                    }
                    deleted = deleted.wrapping_add(1);
                }
                i = i.wrapping_add(2);
            }
            TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(s, *kNoUint32.p(), __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(added.wrapping_sub(deleted)), *kNoUint32.p());
            offset = offset.wrapping_add(count);
            exponent = exponent.wrapping_add(1);
        }
        // Some internal consistency checks on the test itself:
        // Check that those entries that we expect are indeed present.
        let mut i: i32 = 0;
        while i < offset {
            {
                let mut key = rt::room!(string);
                {
                    rt::temp!(t_9, string);
                    op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"key".as_ptr(), {
                        to_string_i32(t_9.p(), i);
                        t_9.live()
                    });
                }
                let _key_3 = rt::guard(&raw mut key);
                let mut value = rt::room!(string);
                {
                    rt::temp!(t_10, string);
                    op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"value".as_ptr(), {
                        to_string_i32(t_10.p(), i);
                        t_10.live()
                    });
                }
                let _value_2 = rt::guard(&raw mut value);
                {
                    rt::temp!(t_11, Key);
                    rt::temp!(t_13, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                    let v_12 = t_11.p();
                    string::__Cr_ctor_string_ref_366d5(&raw mut (*v_12).str_, &raw const key);
                    (*v_12).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                    (*v_12).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                    TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__d87d8(s, t_11.live(), *kIndexUnknown.p(), {
                        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_13.p(), &raw mut value);
                        t_13.live()
                    }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(SharedSwissTableTests::<CSATestRunner>::distinct_details(i, 0)));
                }
            }
            i = i.wrapping_add(2);
        }
        TestSequence::<CSATestRunner>::test_swiss_hash_table_VerifyHeap_a5610(s);
    }
}

impl SharedSwissTableTests_TestResize1_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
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
                    rt::temp!(t_1, string);
                    op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"key".as_ptr(), {
                        to_string_i32(t_1.p(), offset.wrapping_add(i));
                        t_1.live()
                    });
                }
                let _key = rt::guard(&raw mut key);
                let mut value = rt::room!(string);
                {
                    rt::temp!(t_2, string);
                    op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"value".as_ptr(), {
                        to_string_i32(t_2.p(), offset.wrapping_add(i));
                        t_2.live()
                    });
                }
                let _value = rt::guard(&raw mut value);
                {
                    rt::temp!(t_3, Key);
                    rt::temp!(t_5, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                    let v_4 = t_3.p();
                    string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                    (*v_4).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                    (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                    TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_31591(s, t_3.live(), {
                        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_5.p(), &raw mut value);
                        t_5.live()
                    }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(SharedSwissTableTests::<RuntimeTestRunner>::distinct_details(i, offset)));
                }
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
                        rt::temp!(t_6, string);
                        op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"key".as_ptr(), {
                            to_string_i32(t_6.p(), offset.wrapping_add(i));
                            t_6.live()
                        });
                    }
                    let _key_2 = rt::guard(&raw mut key);
                    {
                        rt::temp!(t_7, Key);
                        let v_8 = t_7.p();
                        string::__Cr_ctor_string_ref_366d5(&raw mut (*v_8).str_, &raw const key);
                        (*v_8).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                        (*v_8).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_c6263(
                            s,
                            t_7.live(),
                        );
                    }
                    deleted = deleted.wrapping_add(1);
                }
                i = i.wrapping_add(2);
            }
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, *kNoUint32.p(), __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(added.wrapping_sub(deleted)), *kNoUint32.p());
            offset = offset.wrapping_add(count);
            exponent = exponent.wrapping_add(1);
        }
        // Some internal consistency checks on the test itself:
        // Check that those entries that we expect are indeed present.
        let mut i: i32 = 0;
        while i < offset {
            {
                let mut key = rt::room!(string);
                {
                    rt::temp!(t_9, string);
                    op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"key".as_ptr(), {
                        to_string_i32(t_9.p(), i);
                        t_9.live()
                    });
                }
                let _key_3 = rt::guard(&raw mut key);
                let mut value = rt::room!(string);
                {
                    rt::temp!(t_10, string);
                    op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"value".as_ptr(), {
                        to_string_i32(t_10.p(), i);
                        t_10.live()
                    });
                }
                let _value_2 = rt::guard(&raw mut value);
                {
                    rt::temp!(t_11, Key);
                    rt::temp!(t_13, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                    let v_12 = t_11.p();
                    string::__Cr_ctor_string_ref_366d5(&raw mut (*v_12).str_, &raw const key);
                    (*v_12).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                    (*v_12).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                    TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__4308d(s, t_11.live(), *kIndexUnknown.p(), {
                        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_13.p(), &raw mut value);
                        t_13.live()
                    }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(SharedSwissTableTests::<RuntimeTestRunner>::distinct_details(i, 0)));
                }
            }
            i = i.wrapping_add(2);
        }
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_VerifyHeap_5077f(s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestResize2_Lambda<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestResize2_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        let count = SwissNameDictionary::MaxUsableCapacity((*s).initial_capacity);
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::ctor_0(t_1.p(), c"resize2".as_ptr(), rt::zeroed!(allocator<i8>));
            SharedSwissTableTests::<CSATestRunner>::AddMultiple(
                s,
                count,
                t_1.live(),
                {
                    string::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                0,
            );
        }
        // No resize:
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd((*s).initial_capacity),
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(count),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
        );
        {
            rt::temp!(t_3, Key);
            rt::temp!(t_5, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_4 = t_3.p();
            string::ctor_0(&raw mut (*v_4).str_, c"key causing resize".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_4).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_4a871(s, t_3.live(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_430f6(t_5.p(), kNoValue.p());
                t_5.live()
            }, *kNoDetails.p());
        }
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(2u32.wrapping_mul((*s).initial_capacity)),
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(count.wrapping_add(1)),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
        );
    }
}

impl SharedSwissTableTests_TestResize2_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        let count = SwissNameDictionary::MaxUsableCapacity((*s).initial_capacity);
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::ctor_0(t_1.p(), c"resize2".as_ptr(), rt::zeroed!(allocator<i8>));
            SharedSwissTableTests::<RuntimeTestRunner>::AddMultiple_TestSequence_RuntimeTestRunner_ref(
                s,
                count,
                t_1.live(),
                {
                    string::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                0,
            );
        }
        // No resize:
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd((*s).initial_capacity), __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(count), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0));
        {
            rt::temp!(t_3, Key);
            rt::temp!(t_5, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_4 = t_3.p();
            string::ctor_0(&raw mut (*v_4).str_, c"key causing resize".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_4).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_31591(s, t_3.live(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_optional_string_ref_430f6(t_5.p(), kNoValue.p());
                t_5.live()
            }, *kNoDetails.p());
        }
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(2u32.wrapping_mul((*s).initial_capacity)), __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(count.wrapping_add(1)), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestAtFullCapacity_Lambda<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestAtFullCapacity_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            SharedSwissTableTests::<CSATestRunner>::AddMultiple(
                s,
                (*s).initial_capacity,
                {
                    string::ctor_0(t_1.p(), c"k_full_capacity".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                {
                    string::ctor_0(t_2.p(), c"v_full_capacity".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                0,
            );
        }
        // No resize must have happened.
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd((*s).initial_capacity),
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd((*s).initial_capacity),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
        );
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            SharedSwissTableTests::<CSATestRunner>::CheckMultiple(
                s,
                (*s).initial_capacity,
                {
                    string::ctor_0(t_3.p(), c"k_full_capacity".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                {
                    string::ctor_0(t_4.p(), c"v_full_capacity".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                0,
            );
        }
        // Must make sure that the first |SwissNameDictionary::kGroupWidth|
        // entries of the ctrl table contain a kEmpty, so that an unsuccessful
        // search stop, instead of going into an infinite loop. Therefore,
        // search for a fake key whose H1 is 0, making us start from ctrl
        // table bucket 0.
        {
            rt::temp!(t_5, Key);
            let v_6 = t_5.p();
            string::ctor_0(&raw mut (*v_6).str_, c"non_existing_key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_6).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(0));
            (*v_6).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_T_389_124fd(FakeH2 { value: 1 });
            TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckKeyAbsent_Key_ref_53fce(s, t_5.live());
        }
    }
}

impl SharedSwissTableTests_TestAtFullCapacity_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            SharedSwissTableTests::<RuntimeTestRunner>::AddMultiple_TestSequence_RuntimeTestRunner_ref(
                s,
                (*s).initial_capacity,
                {
                    string::ctor_0(t_1.p(), c"k_full_capacity".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                {
                    string::ctor_0(t_2.p(), c"v_full_capacity".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                0,
            );
        }
        // No resize must have happened.
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd((*s).initial_capacity), __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd((*s).initial_capacity), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0));
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            SharedSwissTableTests::<RuntimeTestRunner>::CheckMultiple_TestSequence_RuntimeTestRunner_ref(
                s,
                (*s).initial_capacity,
                {
                    string::ctor_0(t_3.p(), c"k_full_capacity".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                {
                    string::ctor_0(t_4.p(), c"v_full_capacity".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                0,
            );
        }
        // Must make sure that the first |SwissNameDictionary::kGroupWidth|
        // entries of the ctrl table contain a kEmpty, so that an unsuccessful
        // search stop, instead of going into an infinite loop. Therefore,
        // search for a fake key whose H1 is 0, making us start from ctrl
        // table bucket 0.
        {
            rt::temp!(t_5, Key);
            let v_6 = t_5.p();
            string::ctor_0(&raw mut (*v_6).str_, c"non_existing_key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_6).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(0));
            (*v_6).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_T_389_124fd(FakeH2 { value: 1 });
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckKeyAbsent_Key_ref_750d3(s, t_5.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestSameH2_Lambda<TestRunner> {
    pub i: *mut u32,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestSameH2_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        // Let's try a few different values for h1, starting at big_modulus;.
        let first_h1 = (*(*this).i).wrapping_mul(13).wrapping_add(kBigModulus);
        let second_h1 = first_h1.wrapping_add((*s).initial_capacity);
        let first_entry: u32 = rt::rem(first_h1, (*s).initial_capacity);
        let second_entry: u32 = rt::rem(first_h1.wrapping_add(1), (*s).initial_capacity);
        // Add two keys with same H1 modulo capacity and same H2.
        let mut k1 = rt::room!(Key);
        string::ctor_0(&raw mut k1.str_, c"first_key".as_ptr(), rt::zeroed!(allocator<i8>));
        k1.h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(first_h1));
        k1.h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_T_389_124fd(FakeH2 { value: 42 });
        let _k1 = rt::guard(&raw mut k1);
        let mut k2 = rt::room!(Key);
        string::ctor_0(&raw mut k2.str_, c"second_key".as_ptr(), rt::zeroed!(allocator<i8>));
        k2.h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(second_h1));
        k2.h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_T_389_124fd(FakeH2 { value: 42 });
        let _k2 = rt::guard(&raw mut k2);
        {
            rt::temp!(t_1, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<3>(
                t_1.p(),
                c"v1".as_ptr() as *const [i8; 3],
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_4a871(s, &raw const k1, t_1.live(), *kNoDetails.p());
        }
        {
            rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<3>(
                t_2.p(),
                c"v2".as_ptr() as *const [i8; 3],
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_4a871(s, &raw const k2, t_2.live(), *kNoDetails.p());
        }
        {
            rt::temp!(t_3, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__d87d8(s, &raw const k1, __Cr_optional_15d95::<InternalIndex>::__Cr_new_T_389_124fd(InternalIndex::new(first_entry as usize)), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<3>(t_3.p(), c"v1".as_ptr() as *const [i8; 3]);
                t_3.live()
            }, *kNoDetails.p());
        }
        {
            rt::temp!(t_4, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__d87d8(s, &raw const k2, __Cr_optional_15d95::<InternalIndex>::__Cr_new_T_389_124fd(InternalIndex::new(second_entry as usize)), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<3>(t_4.p(), c"v2".as_ptr() as *const [i8; 3]);
                t_4.live()
            }, *kNoDetails.p());
        }
        // Deletion works, too.
        TestSequence::<CSATestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_e1f93(s, &raw const k2);
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckHasKey_Key_ref_5ecbf(s, &raw const k1);
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckKeyAbsent_Key_ref_53fce(s, &raw const k2);
        *(*this).i = (*(*this).i).wrapping_add(1);
    }
}

impl SharedSwissTableTests_TestSameH2_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        // Let's try a few different values for h1, starting at big_modulus;.
        let first_h1 = (*(*this).i).wrapping_mul(13).wrapping_add(kBigModulus);
        let second_h1 = first_h1.wrapping_add((*s).initial_capacity);
        let first_entry: u32 = rt::rem(first_h1, (*s).initial_capacity);
        let second_entry: u32 = rt::rem(first_h1.wrapping_add(1), (*s).initial_capacity);
        // Add two keys with same H1 modulo capacity and same H2.
        let mut k1 = rt::room!(Key);
        string::ctor_0(&raw mut k1.str_, c"first_key".as_ptr(), rt::zeroed!(allocator<i8>));
        k1.h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(first_h1));
        k1.h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_T_389_124fd(FakeH2 { value: 42 });
        let _k1 = rt::guard(&raw mut k1);
        let mut k2 = rt::room!(Key);
        string::ctor_0(&raw mut k2.str_, c"second_key".as_ptr(), rt::zeroed!(allocator<i8>));
        k2.h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(second_h1));
        k2.h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_T_389_124fd(FakeH2 { value: 42 });
        let _k2 = rt::guard(&raw mut k2);
        {
            rt::temp!(t_1, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<3>(
                t_1.p(),
                c"v1".as_ptr() as *const [i8; 3],
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_31591(s, &raw const k1, t_1.live(), *kNoDetails.p());
        }
        {
            rt::temp!(t_2, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<3>(
                t_2.p(),
                c"v2".as_ptr() as *const [i8; 3],
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_31591(s, &raw const k2, t_2.live(), *kNoDetails.p());
        }
        {
            rt::temp!(t_3, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__4308d(s, &raw const k1, __Cr_optional_15d95::<InternalIndex>::__Cr_new_T_389_124fd(InternalIndex::new(first_entry as usize)), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<3>(t_3.p(), c"v1".as_ptr() as *const [i8; 3]);
                t_3.live()
            }, *kNoDetails.p());
        }
        {
            rt::temp!(t_4, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__4308d(s, &raw const k2, __Cr_optional_15d95::<InternalIndex>::__Cr_new_T_389_124fd(InternalIndex::new(second_entry as usize)), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<3>(t_4.p(), c"v2".as_ptr() as *const [i8; 3]);
                t_4.live()
            }, *kNoDetails.p());
        }
        // Deletion works, too.
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_c6263(s, &raw const k2);
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckHasKey_Key_ref_bf433(s, &raw const k1);
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckKeyAbsent_Key_ref_750d3(s, &raw const k2);
        *(*this).i = (*(*this).i).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestReAddSameKey_Lambda<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestReAddSameKey_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        {
            rt::temp!(t_1, Key);
            rt::temp!(t_3, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_2 = t_1.p();
            string::ctor_0(&raw mut (*v_2).str_, c"some_key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_2).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_2).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_4a871(s, t_1.live(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<11>(t_3.p(), c"some_value".as_ptr() as *const [i8; 11]);
                t_3.live()
            }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(SharedSwissTableTests::<CSATestRunner>::distinct_details(0, 0)));
        }
        {
            rt::temp!(t_4, Key);
            let v_5 = t_4.p();
            string::ctor_0(&raw mut (*v_5).str_, c"some_key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_5).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_5).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_e1f93(s, t_4.live());
        }
        {
            rt::temp!(t_6, Key);
            rt::temp!(t_8, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_7 = t_6.p();
            string::ctor_0(&raw mut (*v_7).str_, c"some_key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_7).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_7).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_4a871(s, t_6.live(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<10>(t_8.p(), c"new_value".as_ptr() as *const [i8; 10]);
                t_8.live()
            }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(SharedSwissTableTests::<CSATestRunner>::distinct_details(1, 0)));
        }
        {
            rt::temp!(t_9, Key);
            rt::temp!(t_11, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_10 = t_9.p();
            string::ctor_0(&raw mut (*v_10).str_, c"some_key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_10).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_10).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__d87d8(s, t_9.live(), *kIndexUnknown.p(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<10>(t_11.p(), c"new_value".as_ptr() as *const [i8; 10]);
                t_11.live()
            }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(SharedSwissTableTests::<CSATestRunner>::distinct_details(1, 0)));
        }
        {
            rt::temp!(t_13, [string; 1]);
            rt::temp!(t_12, vector_string);
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                t_12.p(),
                initializer_list::<string> {
                    __begin_: {
                        string::ctor_0(t_13.p() as *mut string, c"some_key".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_13.live()
                    } as *const string,
                    __size_: 1,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckEnumerationOrder_vector_string_ref_c67b3(
                s,
                t_12.live(),
            );
        }
    }
}

impl SharedSwissTableTests_TestReAddSameKey_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        {
            rt::temp!(t_1, Key);
            rt::temp!(t_3, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_2 = t_1.p();
            string::ctor_0(&raw mut (*v_2).str_, c"some_key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_2).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_2).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_31591(s, t_1.live(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<11>(t_3.p(), c"some_value".as_ptr() as *const [i8; 11]);
                t_3.live()
            }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(SharedSwissTableTests::<RuntimeTestRunner>::distinct_details(0, 0)));
        }
        {
            rt::temp!(t_4, Key);
            let v_5 = t_4.p();
            string::ctor_0(&raw mut (*v_5).str_, c"some_key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_5).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_5).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_c6263(s, t_4.live());
        }
        {
            rt::temp!(t_6, Key);
            rt::temp!(t_8, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_7 = t_6.p();
            string::ctor_0(&raw mut (*v_7).str_, c"some_key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_7).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_7).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_31591(s, t_6.live(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<10>(t_8.p(), c"new_value".as_ptr() as *const [i8; 10]);
                t_8.live()
            }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(SharedSwissTableTests::<RuntimeTestRunner>::distinct_details(1, 0)));
        }
        {
            rt::temp!(t_9, Key);
            rt::temp!(t_11, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_10 = t_9.p();
            string::ctor_0(&raw mut (*v_10).str_, c"some_key".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_10).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_10).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__4308d(s, t_9.live(), *kIndexUnknown.p(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<10>(t_11.p(), c"new_value".as_ptr() as *const [i8; 10]);
                t_11.live()
            }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(SharedSwissTableTests::<RuntimeTestRunner>::distinct_details(1, 0)));
        }
        {
            rt::temp!(t_13, [string; 1]);
            rt::temp!(t_12, vector_string);
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                t_12.p(),
                initializer_list::<string> {
                    __begin_: {
                        string::ctor_0(t_13.p() as *mut string, c"some_key".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_13.live()
                    } as *const string,
                    __size_: 1,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckEnumerationOrder_vector_string_ref_05a9c(
                s,
                t_12.live(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestBeyondInitialGroup_Lambda<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestBeyondInitialGroup_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        let h1: u32 = 33; // Arbitrarily chosen.
        let count: u32 = 37; // Will lead to more than 2 groups being filled.
        for i in 0..count {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"key".as_ptr(), {
                    to_string_u32(t_1.p(), i);
                    t_1.live()
                });
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"value".as_ptr(), {
                    to_string_u32(t_2.p(), i);
                    t_2.live()
                });
            }
            let _value = rt::guard(&raw mut value);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
                (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_4a871(s, t_3.live(), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_5.p(), &raw mut value);
                    t_5.live()
                }, *kNoDetails.p());
            }
        }
        {
            rt::temp!(t_6, Key);
            rt::temp!(t_8, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_7 = t_6.p();
            string::ctor_0(&raw mut (*v_7).str_, c"key36".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_7).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
            (*v_7).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__d87d8(s, t_6.live(), *kIndexUnknown.p(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<8>(t_8.p(), c"value36".as_ptr() as *const [i8; 8]);
                t_8.live()
            }, *kNoDetails.p());
        }
        // Deleting something shouldn't disturb further additions.
        {
            rt::temp!(t_9, Key);
            let v_10 = t_9.p();
            string::ctor_0(&raw mut (*v_10).str_, c"key14".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_10).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
            (*v_10).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_e1f93(s, t_9.live());
        }
        {
            rt::temp!(t_11, Key);
            let v_12 = t_11.p();
            string::ctor_0(&raw mut (*v_12).str_, c"key15".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_12).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
            (*v_12).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_e1f93(s, t_11.live());
        }
        {
            rt::temp!(t_13, Key);
            let v_14 = t_13.p();
            string::ctor_0(&raw mut (*v_14).str_, c"key16".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_14).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
            (*v_14).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_e1f93(s, t_13.live());
        }
        {
            rt::temp!(t_15, Key);
            let v_16 = t_15.p();
            string::ctor_0(&raw mut (*v_16).str_, c"key17".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_16).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
            (*v_16).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_e1f93(s, t_15.live());
        }
        {
            rt::temp!(t_17, Key);
            rt::temp!(t_19, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_18 = t_17.p();
            string::ctor_0(&raw mut (*v_18).str_, c"key37".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_18).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
            (*v_18).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_4a871(s, t_17.live(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<8>(t_19.p(), c"value37".as_ptr() as *const [i8; 8]);
                t_19.live()
            }, *kNoDetails.p());
        }
        {
            rt::temp!(t_20, Key);
            rt::temp!(t_22, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_21 = t_20.p();
            string::ctor_0(&raw mut (*v_21).str_, c"key37".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_21).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
            (*v_21).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__d87d8(s, t_20.live(), *kIndexUnknown.p(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<8>(t_22.p(), c"value37".as_ptr() as *const [i8; 8]);
                t_22.live()
            }, *kNoDetails.p());
        }
    }
}

impl SharedSwissTableTests_TestBeyondInitialGroup_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        let h1: u32 = 33; // Arbitrarily chosen.
        let count: u32 = 37; // Will lead to more than 2 groups being filled.
        for i in 0..count {
            let mut key = rt::room!(string);
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"key".as_ptr(), {
                    to_string_u32(t_1.p(), i);
                    t_1.live()
                });
            }
            let _key = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            {
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut value, c"value".as_ptr(), {
                    to_string_u32(t_2.p(), i);
                    t_2.live()
                });
            }
            let _value = rt::guard(&raw mut value);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
                (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_31591(s, t_3.live(), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_57ad3(t_5.p(), &raw mut value);
                    t_5.live()
                }, *kNoDetails.p());
            }
        }
        {
            rt::temp!(t_6, Key);
            rt::temp!(t_8, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_7 = t_6.p();
            string::ctor_0(&raw mut (*v_7).str_, c"key36".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_7).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
            (*v_7).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__4308d(s, t_6.live(), *kIndexUnknown.p(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<8>(t_8.p(), c"value36".as_ptr() as *const [i8; 8]);
                t_8.live()
            }, *kNoDetails.p());
        }
        // Deleting something shouldn't disturb further additions.
        {
            rt::temp!(t_9, Key);
            let v_10 = t_9.p();
            string::ctor_0(&raw mut (*v_10).str_, c"key14".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_10).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
            (*v_10).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_c6263(s, t_9.live());
        }
        {
            rt::temp!(t_11, Key);
            let v_12 = t_11.p();
            string::ctor_0(&raw mut (*v_12).str_, c"key15".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_12).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
            (*v_12).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_c6263(s, t_11.live());
        }
        {
            rt::temp!(t_13, Key);
            let v_14 = t_13.p();
            string::ctor_0(&raw mut (*v_14).str_, c"key16".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_14).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
            (*v_14).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_c6263(s, t_13.live());
        }
        {
            rt::temp!(t_15, Key);
            let v_16 = t_15.p();
            string::ctor_0(&raw mut (*v_16).str_, c"key17".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_16).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
            (*v_16).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_c6263(s, t_15.live());
        }
        {
            rt::temp!(t_17, Key);
            rt::temp!(t_19, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_18 = t_17.p();
            string::ctor_0(&raw mut (*v_18).str_, c"key37".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_18).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
            (*v_18).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_31591(s, t_17.live(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<8>(t_19.p(), c"value37".as_ptr() as *const [i8; 8]);
                t_19.live()
            }, *kNoDetails.p());
        }
        {
            rt::temp!(t_20, Key);
            rt::temp!(t_22, __Cr_optional_695cf<string, __optional_move_base_string_0>);
            let v_21 = t_20.p();
            string::ctor_0(&raw mut (*v_21).str_, c"key37".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_21).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_T_389_124fd(FakeH1::new(h1));
            (*v_21).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__4308d(s, t_20.live(), *kIndexUnknown.p(), {
                __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<8>(t_22.p(), c"value37".as_ptr() as *const [i8; 8]);
                t_22.live()
            }, *kNoDetails.p());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestRehashInplace_Lambda<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestRehashInplace_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        if (*s).initial_capacity <= 8 {
            // Add 3 elements, which will not cause a resize. Then delete the
            // first key before rehasing.

            {
                rt::temp!(t_1, string);
                rt::temp!(t_2, string);
                string::ctor_0(t_1.p(), c"key".as_ptr(), rt::zeroed!(allocator<i8>));
                SharedSwissTableTests::<CSATestRunner>::AddMultiple(
                    s,
                    3,
                    t_1.live(),
                    {
                        string::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    0,
                );
            }
            {
                rt::temp!(t_3, Key);
                let v_4 = t_3.p();
                string::ctor_0(&raw mut (*v_4).str_, c"key0".as_ptr(), rt::zeroed!(allocator<i8>));
                (*v_4).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<CSATestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_e1f93(s, t_3.live());
            }
            // We shouldn't have done a resize on deletion or addition:
            TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(s, __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd((*s).initial_capacity), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(2), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(1));
            TestSequence::<CSATestRunner>::test_swiss_hash_table_RehashInplace_b6796(s);
            {
                rt::temp!(t_5, Key);
                rt::temp!(t_7, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_6 = t_5.p();
                string::ctor_0(&raw mut (*v_6).str_, c"key1".as_ptr(), rt::zeroed!(allocator<i8>));
                (*v_6).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                (*v_6).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__d87d8(s, t_5.live(), *kIndexUnknown.p(), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<7>(t_7.p(), c"value1".as_ptr() as *const [i8; 7]);
                    t_7.live()
                }, *kNoDetails.p());
            }
            {
                rt::temp!(t_8, Key);
                rt::temp!(t_10, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_9 = t_8.p();
                string::ctor_0(&raw mut (*v_9).str_, c"key2".as_ptr(), rt::zeroed!(allocator<i8>));
                (*v_9).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                (*v_9).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__d87d8(s, t_8.live(), *kIndexUnknown.p(), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<7>(t_10.p(), c"value2".as_ptr() as *const [i8; 7]);
                    t_10.live()
                }, *kNoDetails.p());
            }
            {
                rt::temp!(t_12, [string; 2]);
                rt::temp!(t_11, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_11.p(),
                    initializer_list::<string> {
                        __begin_: {
                            let a_13 = t_12.p() as *mut string;
                            string::ctor_0(a_13, c"key1".as_ptr(), rt::zeroed!(allocator<i8>));
                            string::ctor_0(a_13.add(1), c"key2".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_12.live()
                        } as *const string,
                        __size_: 2,
                    },
                );
                TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckEnumerationOrder_vector_string_ref_c67b3(
                    s,
                    t_11.live(),
                );
            }
        } else {
            let count = SwissNameDictionary::MaxUsableCapacity((*s).initial_capacity).wrapping_sub(5);
            {
                rt::temp!(t_14, string);
                rt::temp!(t_15, string);
                string::ctor_0(t_14.p(), c"key".as_ptr(), rt::zeroed!(allocator<i8>));
                SharedSwissTableTests::<CSATestRunner>::AddMultiple(
                    s,
                    count,
                    t_14.live(),
                    {
                        string::ctor_0(t_15.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_15.live()
                    },
                    0,
                );
            }
            {
                rt::temp!(t_16, Key);
                let v_17 = t_16.p();
                string::ctor_0(&raw mut (*v_17).str_, c"key1".as_ptr(), rt::zeroed!(allocator<i8>));
                (*v_17).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                (*v_17).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<CSATestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_e1f93(s, t_16.live());
            }
            {
                rt::temp!(t_18, Key);
                let v_19 = t_18.p();
                string::ctor_0(&raw mut (*v_19).str_, c"key2".as_ptr(), rt::zeroed!(allocator<i8>));
                (*v_19).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                (*v_19).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<CSATestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_e1f93(s, t_18.live());
            }
            {
                rt::temp!(t_22, string);
                rt::temp!(t_20, Key);
                let v_21 = t_20.p();
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut (*v_21).str_, c"key".as_ptr(), {
                    to_string_u32(t_22.p(), count.wrapping_sub(1));
                    t_22.live()
                });
                (*v_21).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                (*v_21).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<CSATestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_e1f93(s, t_20.live());
            }
            // We shouldn't have done a resize on deletion or addition:
            TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(s, __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd((*s).initial_capacity), __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(count.wrapping_sub(3)), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(3));
            TestSequence::<CSATestRunner>::test_swiss_hash_table_RehashInplace_b6796(s);
            let mut expected_enum_order = vector_string::new();
            let _expected_enum_order = rt::guard(&raw mut expected_enum_order);
            for i in 0..count {
                if i == 1 || i == 2 || i == count.wrapping_sub(1) {
                    // These are the keys we deleted.
                    continue;
                }
                let mut key = rt::room!(string);
                {
                    rt::temp!(t_23, string);
                    op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"key".as_ptr(), {
                        to_string_u32(t_23.p(), i);
                        t_23.live()
                    });
                }
                let _key = rt::guard(&raw mut key);
                let d = *vector_PropertyDetails::op_index_const(
                    distinct_property_details.p(),
                    rt::rem(i as usize, vector_PropertyDetails::size(distinct_property_details.p())),
                );
                {
                    rt::temp!(t_24, Key);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, string);
                    rt::temp!(t_26, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                    let v_25 = t_24.p();
                    string::__Cr_ctor_string_ref_366d5(&raw mut (*v_25).str_, &raw const key);
                    (*v_25).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                    (*v_25).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                    TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__d87d8(s, t_24.live(), *kIndexUnknown.p(), {
                        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_f6363(t_26.p(), {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_27.p(), c"value".as_ptr(), {
                                to_string_u32(t_28.p(), i);
                                t_28.live()
                            });
                            t_27.live()
                        });
                        t_26.live()
                    }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(d));
                }
                vector_string::__Cr_push_back_string_ref_ccded(&raw mut expected_enum_order, &raw const key);
            }
            TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckEnumerationOrder_vector_string_ref_c67b3(
                s,
                &raw const expected_enum_order,
            );
        }
    }
}

impl SharedSwissTableTests_TestRehashInplace_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        if (*s).initial_capacity <= 8 {
            // Add 3 elements, which will not cause a resize. Then delete the
            // first key before rehasing.

            {
                rt::temp!(t_1, string);
                rt::temp!(t_2, string);
                string::ctor_0(t_1.p(), c"key".as_ptr(), rt::zeroed!(allocator<i8>));
                SharedSwissTableTests::<RuntimeTestRunner>::AddMultiple_TestSequence_RuntimeTestRunner_ref(
                    s,
                    3,
                    t_1.live(),
                    {
                        string::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    0,
                );
            }
            {
                rt::temp!(t_3, Key);
                let v_4 = t_3.p();
                string::ctor_0(&raw mut (*v_4).str_, c"key0".as_ptr(), rt::zeroed!(allocator<i8>));
                (*v_4).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_c6263(s, t_3.live());
            }
            // We shouldn't have done a resize on deletion or addition:
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd((*s).initial_capacity), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(2), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(1));
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_RehashInplace_9bb69(s);
            {
                rt::temp!(t_5, Key);
                rt::temp!(t_7, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_6 = t_5.p();
                string::ctor_0(&raw mut (*v_6).str_, c"key1".as_ptr(), rt::zeroed!(allocator<i8>));
                (*v_6).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                (*v_6).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__4308d(s, t_5.live(), *kIndexUnknown.p(), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<7>(t_7.p(), c"value1".as_ptr() as *const [i8; 7]);
                    t_7.live()
                }, *kNoDetails.p());
            }
            {
                rt::temp!(t_8, Key);
                rt::temp!(t_10, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                let v_9 = t_8.p();
                string::ctor_0(&raw mut (*v_9).str_, c"key2".as_ptr(), rt::zeroed!(allocator<i8>));
                (*v_9).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                (*v_9).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__4308d(s, t_8.live(), *kIndexUnknown.p(), {
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::ctor_i8_array_ref::<7>(t_10.p(), c"value2".as_ptr() as *const [i8; 7]);
                    t_10.live()
                }, *kNoDetails.p());
            }
            {
                rt::temp!(t_12, [string; 2]);
                rt::temp!(t_11, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_11.p(),
                    initializer_list::<string> {
                        __begin_: {
                            let a_13 = t_12.p() as *mut string;
                            string::ctor_0(a_13, c"key1".as_ptr(), rt::zeroed!(allocator<i8>));
                            string::ctor_0(a_13.add(1), c"key2".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_12.live()
                        } as *const string,
                        __size_: 2,
                    },
                );
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckEnumerationOrder_vector_string_ref_05a9c(
                    s,
                    t_11.live(),
                );
            }
        } else {
            let count = SwissNameDictionary::MaxUsableCapacity((*s).initial_capacity).wrapping_sub(5);
            {
                rt::temp!(t_14, string);
                rt::temp!(t_15, string);
                string::ctor_0(t_14.p(), c"key".as_ptr(), rt::zeroed!(allocator<i8>));
                SharedSwissTableTests::<RuntimeTestRunner>::AddMultiple_TestSequence_RuntimeTestRunner_ref(
                    s,
                    count,
                    t_14.live(),
                    {
                        string::ctor_0(t_15.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_15.live()
                    },
                    0,
                );
            }
            {
                rt::temp!(t_16, Key);
                let v_17 = t_16.p();
                string::ctor_0(&raw mut (*v_17).str_, c"key1".as_ptr(), rt::zeroed!(allocator<i8>));
                (*v_17).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                (*v_17).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_c6263(s, t_16.live());
            }
            {
                rt::temp!(t_18, Key);
                let v_19 = t_18.p();
                string::ctor_0(&raw mut (*v_19).str_, c"key2".as_ptr(), rt::zeroed!(allocator<i8>));
                (*v_19).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                (*v_19).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_c6263(s, t_18.live());
            }
            {
                rt::temp!(t_22, string);
                rt::temp!(t_20, Key);
                let v_21 = t_20.p();
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut (*v_21).str_, c"key".as_ptr(), {
                    to_string_u32(t_22.p(), count.wrapping_sub(1));
                    t_22.live()
                });
                (*v_21).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                (*v_21).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_c6263(s, t_20.live());
            }
            // We shouldn't have done a resize on deletion or addition:
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd((*s).initial_capacity), __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(count.wrapping_sub(3)), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(3));
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_RehashInplace_9bb69(s);
            let mut expected_enum_order = vector_string::new();
            let _expected_enum_order = rt::guard(&raw mut expected_enum_order);
            for i in 0..count {
                if i == 1 || i == 2 || i == count.wrapping_sub(1) {
                    // These are the keys we deleted.
                    continue;
                }
                let mut key = rt::room!(string);
                {
                    rt::temp!(t_23, string);
                    op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key, c"key".as_ptr(), {
                        to_string_u32(t_23.p(), i);
                        t_23.live()
                    });
                }
                let _key = rt::guard(&raw mut key);
                let d = *vector_PropertyDetails::op_index_const(
                    distinct_property_details.p(),
                    rt::rem(i as usize, vector_PropertyDetails::size(distinct_property_details.p())),
                );
                {
                    rt::temp!(t_24, Key);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, string);
                    rt::temp!(t_26, __Cr_optional_695cf<string, __optional_move_base_string_0>);
                    let v_25 = t_24.p();
                    string::__Cr_ctor_string_ref_366d5(&raw mut (*v_25).str_, &raw const key);
                    (*v_25).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
                    (*v_25).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
                    TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__4308d(s, t_24.live(), *kIndexUnknown.p(), {
                        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_ctor_string_ref_389_f6363(t_26.p(), {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_27.p(), c"value".as_ptr(), {
                                to_string_u32(t_28.p(), i);
                                t_28.live()
                            });
                            t_27.live()
                        });
                        t_26.live()
                    }, __Cr_optional_15d95::<PropertyDetails>::__Cr_new_T_389_124fd(d));
                }
                vector_string::__Cr_push_back_string_ref_ccded(&raw mut expected_enum_order, &raw const key);
            }
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckEnumerationOrder_vector_string_ref_05a9c(
                s,
                &raw const expected_enum_order,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestShrink_Lambda<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestShrink_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        // Filling less than a forth of the table:
        let count: u32 = 4;
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::ctor_0(t_1.p(), c"key".as_ptr(), rt::zeroed!(allocator<i8>));
            SharedSwissTableTests::<CSATestRunner>::AddMultiple(
                s,
                count,
                t_1.live(),
                {
                    string::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                0,
            );
        }
        TestSequence::<CSATestRunner>::test_swiss_hash_table_Shrink_30680(s);
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            string::ctor_0(t_3.p(), c"key".as_ptr(), rt::zeroed!(allocator<i8>));
            SharedSwissTableTests::<CSATestRunner>::CheckMultiple(
                s,
                count,
                t_3.live(),
                {
                    string::ctor_0(t_4.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                0,
            );
        }
        // Shrink doesn't shrink to fit, but only halves the capacity.
        let expected_capacity = (*s).initial_capacity / 2;
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(expected_capacity),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(4),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
        );
        {
            rt::temp!(t_6, [string; 4]);
            rt::temp!(t_5, vector_string);
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                t_5.p(),
                initializer_list::<string> {
                    __begin_: {
                        let a_7 = t_6.p() as *mut string;
                        string::ctor_0(a_7, c"key0".as_ptr(), rt::zeroed!(allocator<i8>));
                        string::ctor_0(a_7.add(1), c"key1".as_ptr(), rt::zeroed!(allocator<i8>));
                        string::ctor_0(a_7.add(2), c"key2".as_ptr(), rt::zeroed!(allocator<i8>));
                        string::ctor_0(a_7.add(3), c"key3".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    } as *const string,
                    __size_: 4,
                },
            );
            TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckEnumerationOrder_vector_string_ref_c67b3(
                s,
                t_5.live(),
            );
        }
        TestSequence::<CSATestRunner>::test_swiss_hash_table_VerifyHeap_a5610(s);
    }
}

impl SharedSwissTableTests_TestShrink_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        // Filling less than a forth of the table:
        let count: u32 = 4;
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::ctor_0(t_1.p(), c"key".as_ptr(), rt::zeroed!(allocator<i8>));
            SharedSwissTableTests::<RuntimeTestRunner>::AddMultiple_TestSequence_RuntimeTestRunner_ref(
                s,
                count,
                t_1.live(),
                {
                    string::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                0,
            );
        }
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Shrink_02de1(s);
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            string::ctor_0(t_3.p(), c"key".as_ptr(), rt::zeroed!(allocator<i8>));
            SharedSwissTableTests::<RuntimeTestRunner>::CheckMultiple_TestSequence_RuntimeTestRunner_ref(
                s,
                count,
                t_3.live(),
                {
                    string::ctor_0(t_4.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                0,
            );
        }
        // Shrink doesn't shrink to fit, but only halves the capacity.
        let expected_capacity = (*s).initial_capacity / 2;
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(expected_capacity), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(4), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0));
        {
            rt::temp!(t_6, [string; 4]);
            rt::temp!(t_5, vector_string);
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                t_5.p(),
                initializer_list::<string> {
                    __begin_: {
                        let a_7 = t_6.p() as *mut string;
                        string::ctor_0(a_7, c"key0".as_ptr(), rt::zeroed!(allocator<i8>));
                        string::ctor_0(a_7.add(1), c"key1".as_ptr(), rt::zeroed!(allocator<i8>));
                        string::ctor_0(a_7.add(2), c"key2".as_ptr(), rt::zeroed!(allocator<i8>));
                        string::ctor_0(a_7.add(3), c"key3".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    } as *const string,
                    __size_: 4,
                },
            );
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckEnumerationOrder_vector_string_ref_05a9c(
                s,
                t_5.live(),
            );
        }
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_VerifyHeap_5077f(s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestShrinkToInitial_Lambda<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestShrinkToInitial_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        TestSequence::<CSATestRunner>::test_swiss_hash_table_Shrink_30680(s);
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SwissNameDictionary::kInitialCapacity),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
        );
    }
}

impl SharedSwissTableTests_TestShrinkToInitial_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_Shrink_02de1(s);
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(SwissNameDictionary::kInitialCapacity), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_TestShrinkOnDelete_Lambda<TestRunner> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<TestRunner>,
}

impl SharedSwissTableTests_TestShrinkOnDelete_Lambda<CSATestRunner> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence<CSATestRunner>) {
        // Adds key0 ... key9:
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::ctor_0(t_1.p(), c"key".as_ptr(), rt::zeroed!(allocator<i8>));
            SharedSwissTableTests::<CSATestRunner>::AddMultiple(
                s,
                10,
                t_1.live(),
                {
                    string::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                0,
            );
        }
        // We remove some entries. Each time less than a forth of the table is
        // used by present entries, it's shrunk to half.

        {
            rt::temp!(t_3, Key);
            let v_4 = t_3.p();
            string::ctor_0(&raw mut (*v_4).str_, c"key9".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_4).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_e1f93(s, t_3.live());
        }
        {
            rt::temp!(t_5, Key);
            let v_6 = t_5.p();
            string::ctor_0(&raw mut (*v_6).str_, c"key8".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_6).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_6).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_e1f93(s, t_5.live());
        }
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(32),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(8),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(2),
        );
        {
            rt::temp!(t_7, Key);
            let v_8 = t_7.p();
            string::ctor_0(&raw mut (*v_8).str_, c"key7".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_8).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_8).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<CSATestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_e1f93(s, t_7.live());
        }
        // Deleted count is 0 after rehash.
        TestSequence::<CSATestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
            s,
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(16),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(7),
            __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0),
        );
    }
}

impl SharedSwissTableTests_TestShrinkOnDelete_Lambda<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn call_TestSequence_RuntimeTestRunner_ref(this: *const Self, s: *mut TestSequence<RuntimeTestRunner>) {
        // Adds key0 ... key9:
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::ctor_0(t_1.p(), c"key".as_ptr(), rt::zeroed!(allocator<i8>));
            SharedSwissTableTests::<RuntimeTestRunner>::AddMultiple_TestSequence_RuntimeTestRunner_ref(
                s,
                10,
                t_1.live(),
                {
                    string::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                0,
            );
        }
        // We remove some entries. Each time less than a forth of the table is
        // used by present entries, it's shrunk to half.

        {
            rt::temp!(t_3, Key);
            let v_4 = t_3.p();
            string::ctor_0(&raw mut (*v_4).str_, c"key9".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_4).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_4).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_c6263(s, t_3.live());
        }
        {
            rt::temp!(t_5, Key);
            let v_6 = t_5.p();
            string::ctor_0(&raw mut (*v_6).str_, c"key8".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_6).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_6).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_c6263(s, t_5.live());
        }
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(32), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(8), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(2));
        {
            rt::temp!(t_7, Key);
            let v_8 = t_7.p();
            string::ctor_0(&raw mut (*v_8).str_, c"key7".as_ptr(), rt::zeroed!(allocator<i8>));
            (*v_8).h1_override = __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043();
            (*v_8).h2_override = __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043();
            TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_DeleteByKey_Key_ref_c6263(s, t_7.live());
        }
        // Deleted count is 0 after rehash.
        TestSequence::<RuntimeTestRunner>::test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(s, __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(16), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(7), __Cr_optional_15d95::<u32>::__Cr_new_i32_0_i32_ref_389_74928(0));
    }
}
