// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-name-dictionary-shared-tests.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::optional::optional_string;
use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8_3740, string};
use crate::lib::string_view::string_view;
use crate::src::common::globals::allocation_type;
use crate::src::copies::lib::__optional::optional::optional_u32;
use crate::src::copies::lib::__vector::vector::vector_u32;
use crate::src::copies::lib::initializer_list::initializer_list_u32;
use crate::src::copies::lib::string::op_add_i8_char_traits_i8_allocator_i8_string_ref;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_Name, DirectHandle_Object, DirectHandle_String_, DirectHandle_Symbol, handle_Smi,
};
use crate::src::heap::factory::Factory;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::property_details::{DONT_DELETE, PropertyDetails, property_cell_type, property_kind};
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::test_::unittests::copies::lib::__functional::function::{__Cr_function_fn_b5f4b, __Cr_function_fn_e37d6};
use crate::test_::unittests::copies::lib::__optional::optional::{
    FakeH1Opt, FakeH2Opt, optional_Handle_Object, optional_InternalIndex, optional_PropertyDetails,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_PropertyDetails;
use crate::test_::unittests::objects::swiss_name_dictionary_csa_unittest::CSATestRunner;
use crate::test_::unittests::objects::swiss_name_dictionary_infra::{
    FakeH1, FakeH2, Key, TestSequence_CSATestRunner, TestSequence_RuntimeTestRunner, distinct_property_details,
    kIndexUnknown, kNoDetails, kNoUint32, kNoValue,
};
use crate::test_::unittests::objects::swiss_name_dictionary_unittest::RuntimeTestRunner;
use crate::third_party::libc__::src::src::string::{to_string_i32, to_string_u32};

// This class contains test cases for SwissNameDictionary that can be executed
// by different "test runners", which are supplied as a template parameter. The
// TestRunner determines how the operations on dictionaries are actually
// executed. Currently there are two TestRunners: RuntimeTestRunner calls C++
// functions, whereas CSATestRunner executes dictionary operations by executing
// CSA-generated code.
// To execute the tests, use DEFINE_SHARED_SWISS_TABLE_TESTS (see below) with
// an appropriate test fixture and TestRunner.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner {
    // We add this value when we want to create fake H1 values to prevent us from
    // accidentally creating an overall hash of 0, which is forbidden. Due to all
    // H1 values are used modulo the capacity of the table, this has no further
    // effects. Note that using just this value itself as an H1 value means that a
    // key will (try to) occupy bucket 0.
    pub const kBigModulus: u32 = 1 << 22;
}

impl SharedSwissTableTests_RuntimeTestRunner {
    pub const kBigModulus: u32 = 1 << 22;
}

impl SharedSwissTableTests_CSATestRunner {
    // Returns elements from TS::distinct_property_details in a deterministic
    // order. Subsequent calls with increasing |index| (and the same |offset|)
    // will return pairwise different values until |index| has risen by more than
    // {TS::distinct_property_details.size()}.
    #[inline]
    pub unsafe fn distinct_details(index: i32, offset: i32) -> PropertyDetails {
        let size = vector_PropertyDetails::size(distinct_property_details.p()) as i32;
        *vector_PropertyDetails::op_index_const(
            distinct_property_details.p(),
            rt::rem(index.wrapping_add(offset), size) as usize,
        )
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn distinct_details(index: i32, offset: i32) -> PropertyDetails {
        let size = vector_PropertyDetails::size(distinct_property_details.p()) as i32;
        *vector_PropertyDetails::op_index_const(
            distinct_property_details.p(),
            rt::rem(index.wrapping_add(offset), size) as usize,
        )
    }
}

impl SharedSwissTableTests_CSATestRunner {
    // Adds elements at the boundaries of the table, e.g. to buckets 0, 1,
    // Capacity() - 2, and Capacity() - 1. (But only three of those if the table
    // can't hold 4 elements without resizing).
    #[inline]
    pub unsafe fn AddAtBoundaries(s: *mut TestSequence_CSATestRunner) {
        let capacity = (*s).initial_capacity;
        let mut interesting_indices = rt::room!(vector_u32);
        TestSequence_CSATestRunner::boundary_indices(&raw mut interesting_indices, capacity);
        let _interesting_indices = rt::guard(&raw mut interesting_indices);
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(capacity),
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
        );
        let mut count: i32 = 0;
        for index in rt::values(
            vector_u32::begin(&raw mut interesting_indices).__i_,
            vector_u32::end(&raw mut interesting_indices).__i_,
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
                rt::temp!(t_5, optional_string);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(index.wrapping_add(Self::kBigModulus)));
                (*v_4).h2_override = FakeH2Opt::new();
                TestSequence_CSATestRunner::Add(
                    s,
                    t_3.live(),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_5.p(), &raw mut value);
                        t_5.live()
                    },
                    optional_PropertyDetails::new_PropertyDetails_ref_0(details),
                );
            }
        }
        // We didn't want to cause a resize:
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(capacity),
            optional_u32::new(),
            optional_u32::new(),
        );
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn AddAtBoundaries(s: *mut TestSequence_RuntimeTestRunner) {
        let capacity = (*s).initial_capacity;
        let mut interesting_indices = rt::room!(vector_u32);
        TestSequence_RuntimeTestRunner::boundary_indices(&raw mut interesting_indices, capacity);
        let _interesting_indices = rt::guard(&raw mut interesting_indices);
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(capacity),
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
        );
        let mut count: i32 = 0;
        for index in rt::values(
            vector_u32::begin(&raw mut interesting_indices).__i_,
            vector_u32::end(&raw mut interesting_indices).__i_,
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
                rt::temp!(t_5, optional_string);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(index.wrapping_add(Self::kBigModulus)));
                (*v_4).h2_override = FakeH2Opt::new();
                TestSequence_RuntimeTestRunner::Add(
                    s,
                    t_3.live(),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_5.p(), &raw mut value);
                        t_5.live()
                    },
                    optional_PropertyDetails::new_PropertyDetails_ref_0(details),
                );
            }
        }
        // We didn't want to cause a resize:
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(capacity),
            optional_u32::new(),
            optional_u32::new(),
        );
    }
}

impl SharedSwissTableTests_CSATestRunner {
    // Adds |count| entries to the table, using their unmodified hashes, of the
    // form key_i -> (value_i, details_i), where key_i and value_i are build from
    // appending the actual index (e.g., 0, ...., counts - 1) to |key_prefix| and
    // |value_prefix|, respectively. The property details are taken from
    // |distinct_property_details|.
    #[inline]
    pub unsafe fn AddMultiple(
        s: *mut TestSequence_CSATestRunner,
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
                rt::temp!(t_5, optional_string);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = FakeH1Opt::new();
                (*v_4).h2_override = FakeH2Opt::new();
                TestSequence_CSATestRunner::Add(
                    s,
                    t_3.live(),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_5.p(), &raw mut value);
                        t_5.live()
                    },
                    optional_PropertyDetails::new_PropertyDetails_ref_0(d),
                );
            }
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn AddMultiple(
        s: *mut TestSequence_RuntimeTestRunner,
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
                rt::temp!(t_5, optional_string);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = FakeH1Opt::new();
                (*v_4).h2_override = FakeH2Opt::new();
                TestSequence_RuntimeTestRunner::Add(
                    s,
                    t_3.live(),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_5.p(), &raw mut value);
                        t_5.live()
                    },
                    optional_PropertyDetails::new_PropertyDetails_ref_0(d),
                );
            }
        }
    }
}

impl SharedSwissTableTests_CSATestRunner {
    // Checks that |count| entries exist, as they would have been added by a call
    // to AddMultiple with the same arguments.
    #[inline]
    pub unsafe fn CheckMultiple(
        s: *mut TestSequence_CSATestRunner,
        count: u32,
        key_prefix: *mut string,
        value_prefix: *mut string,
        details_offset: i32,
    ) {
        let mut expected_keys = vector_string::__Cr_new_5aa64();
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
                rt::temp!(t_5, optional_string);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = FakeH1Opt::new();
                (*v_4).h2_override = FakeH2Opt::new();
                TestSequence_CSATestRunner::CheckDataAtKey(
                    s,
                    t_3.live(),
                    *kIndexUnknown.p(),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_5.p(), &raw mut value);
                        t_5.live()
                    },
                    optional_PropertyDetails::new_PropertyDetails_ref_0(d),
                );
            }
        }
        TestSequence_CSATestRunner::CheckEnumerationOrder(s, &raw const expected_keys);
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn CheckMultiple(
        s: *mut TestSequence_RuntimeTestRunner,
        count: u32,
        key_prefix: *mut string,
        value_prefix: *mut string,
        details_offset: i32,
    ) {
        let mut expected_keys = vector_string::__Cr_new_5aa64();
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
                rt::temp!(t_5, optional_string);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = FakeH1Opt::new();
                (*v_4).h2_override = FakeH2Opt::new();
                TestSequence_RuntimeTestRunner::CheckDataAtKey(
                    s,
                    t_3.live(),
                    *kIndexUnknown.p(),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_5.p(), &raw mut value);
                        t_5.live()
                    },
                    optional_PropertyDetails::new_PropertyDetails_ref_0(d),
                );
            }
        }
        TestSequence_RuntimeTestRunner::CheckEnumerationOrder(s, &raw const expected_keys);
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestAllocation(isolate: *mut Isolate) {
        {
            rt::large_temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_de57c(
                t_1.p(),
                SharedSwissTableTests_CSATestRunner_TestAllocation_Lambda { _empty: 0 },
            );
            TestSequence_CSATestRunner::WithAllInterestingInitialCapacities(isolate, t_1.live());
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestAllocation(isolate: *mut Isolate) {
        {
            rt::large_temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_1b7e8(
                t_1.p(),
                SharedSwissTableTests_RuntimeTestRunner_TestAllocation_Lambda { _empty: 0 },
            );
            TestSequence_RuntimeTestRunner::WithAllInterestingInitialCapacities(isolate, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestAllocation_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestAllocation_Lambda {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestAllocation_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        // The test runner does the allocation automatically.
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f((*s).initial_capacity),
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
        );
        TestSequence_CSATestRunner::VerifyHeap(s);
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestAllocation_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        // The test runner does the allocation automatically.
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f((*s).initial_capacity),
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
        );
        TestSequence_RuntimeTestRunner::VerifyHeap(s);
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestSimpleAdd(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_2f413(
                t_1.p(),
                SharedSwissTableTests_CSATestRunner_TestSimpleAdd_Lambda { _empty: 0 },
            );
            TestSequence_CSATestRunner::WithInitialCapacity(isolate, 4, t_1.live());
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestSimpleAdd(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_a8eca(
                t_1.p(),
                SharedSwissTableTests_RuntimeTestRunner_TestSimpleAdd_Lambda { _empty: 0 },
            );
            TestSequence_RuntimeTestRunner::WithInitialCapacity(isolate, 4, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestSimpleAdd_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestSimpleAdd_Lambda {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestSimpleAdd_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        let key1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value1 = Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        );
        let details1 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(4),
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
        );
        TestSequence_CSATestRunner::CheckKeyAbsent_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
        );
        TestSequence_CSATestRunner::Add_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            DirectHandle_Object::new_String_(value1),
            details1,
        );
        TestSequence_CSATestRunner::CheckDataAtKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            *kIndexUnknown.p(),
            optional_Handle_Object::new_Handle_String__ref_0(value1),
            optional_PropertyDetails::new_PropertyDetails_ref_0(details1),
        );
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(4),
            optional_u32::new_i32_0(1),
            optional_u32::new_i32_0(0),
        );
        let key2 =
            DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(Isolate::factory((*s).isolate), allocation_type::kOld));
        let value2 = handle_Smi(Smi::FromInt(123), (*s).isolate);
        let details2 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence_CSATestRunner::CheckKeyAbsent_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
        );
        TestSequence_CSATestRunner::Add_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            DirectHandle_Object::new_Smi(value2),
            details2,
        );
        TestSequence_CSATestRunner::CheckDataAtKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            *kIndexUnknown.p(),
            optional_Handle_Object::new_Handle_Smi_ref_0(value2),
            optional_PropertyDetails::new_PropertyDetails_ref_0(details2),
        );
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(4),
            optional_u32::new_i32_0(2),
            optional_u32::new_i32_0(0),
        );
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestSimpleAdd_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        let key1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value1 = Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        );
        let details1 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(4),
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
        );
        TestSequence_RuntimeTestRunner::CheckKeyAbsent_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
        );
        TestSequence_RuntimeTestRunner::Add_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            DirectHandle_Object::new_String_(value1),
            details1,
        );
        TestSequence_RuntimeTestRunner::CheckDataAtKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            *kIndexUnknown.p(),
            optional_Handle_Object::new_Handle_String__ref_0(value1),
            optional_PropertyDetails::new_PropertyDetails_ref_0(details1),
        );
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(4),
            optional_u32::new_i32_0(1),
            optional_u32::new_i32_0(0),
        );
        let key2 =
            DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(Isolate::factory((*s).isolate), allocation_type::kOld));
        let value2 = handle_Smi(Smi::FromInt(123), (*s).isolate);
        let details2 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence_RuntimeTestRunner::CheckKeyAbsent_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
        );
        TestSequence_RuntimeTestRunner::Add_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            DirectHandle_Object::new_Smi(value2),
            details2,
        );
        TestSequence_RuntimeTestRunner::CheckDataAtKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            *kIndexUnknown.p(),
            optional_Handle_Object::new_Handle_Smi_ref_0(value2),
            optional_PropertyDetails::new_PropertyDetails_ref_0(details2),
        );
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(4),
            optional_u32::new_i32_0(2),
            optional_u32::new_i32_0(0),
        );
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestSimpleUpdate(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_d9f93(
                t_1.p(),
                SharedSwissTableTests_CSATestRunner_TestSimpleUpdate_Lambda { _empty: 0 },
            );
            TestSequence_CSATestRunner::WithInitialCapacity(isolate, 4, t_1.live());
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestSimpleUpdate(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_68914(
                t_1.p(),
                SharedSwissTableTests_RuntimeTestRunner_TestSimpleUpdate_Lambda { _empty: 0 },
            );
            TestSequence_RuntimeTestRunner::WithInitialCapacity(isolate, 4, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestSimpleUpdate_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestSimpleUpdate_Lambda {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestSimpleUpdate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        let key1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        let details1 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence_CSATestRunner::Add_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            DirectHandle_Object::new_String__DirectHandle_String_(value1),
            details1,
        );
        let key2 =
            DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(Isolate::factory((*s).isolate), allocation_type::kOld));
        let value2 = handle_Smi(Smi::FromInt(123), (*s).isolate);
        let details2 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence_CSATestRunner::Add_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            DirectHandle_Object::new_Smi(value2),
            details2,
        );
        let value1_updated = handle_Smi(Smi::FromInt(456), (*s).isolate);
        let value2_updated = Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            string_view { __data_: c"updated".as_ptr(), __size_: 7 },
        );
        let details1_updated = details2;
        let details2_updated = details1;
        TestSequence_CSATestRunner::UpdateByKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            DirectHandle_Object::new_Smi(value1_updated),
            details1_updated,
        );
        TestSequence_CSATestRunner::CheckDataAtKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            *kIndexUnknown.p(),
            optional_Handle_Object::new_Handle_Smi_ref_0(value1_updated),
            optional_PropertyDetails::new_PropertyDetails_ref_0(details1_updated),
        );
        TestSequence_CSATestRunner::CheckDataAtKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            *kIndexUnknown.p(),
            optional_Handle_Object::new_Handle_Smi_ref_0(value2),
            optional_PropertyDetails::new_PropertyDetails_ref_0(details2),
        );
        TestSequence_CSATestRunner::UpdateByKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            DirectHandle_Object::new_String_(value2_updated),
            details2_updated,
        );
        TestSequence_CSATestRunner::CheckDataAtKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            *kIndexUnknown.p(),
            optional_Handle_Object::new_Handle_Smi_ref_0(value1_updated),
            optional_PropertyDetails::new_PropertyDetails_ref_0(details1_updated),
        );
        TestSequence_CSATestRunner::CheckDataAtKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            *kIndexUnknown.p(),
            optional_Handle_Object::new_Handle_String__ref_0(value2_updated),
            optional_PropertyDetails::new_PropertyDetails_ref_0(details2_updated),
        );
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(4),
            optional_u32::new_i32_0(2),
            optional_u32::new_i32_0(0),
        );
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestSimpleUpdate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        let key1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        let details1 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence_RuntimeTestRunner::Add_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            DirectHandle_Object::new_String__DirectHandle_String_(value1),
            details1,
        );
        let key2 =
            DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(Isolate::factory((*s).isolate), allocation_type::kOld));
        let value2 = handle_Smi(Smi::FromInt(123), (*s).isolate);
        let details2 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence_RuntimeTestRunner::Add_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            DirectHandle_Object::new_Smi(value2),
            details2,
        );
        let value1_updated = handle_Smi(Smi::FromInt(456), (*s).isolate);
        let value2_updated = Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            string_view { __data_: c"updated".as_ptr(), __size_: 7 },
        );
        let details1_updated = details2;
        let details2_updated = details1;
        TestSequence_RuntimeTestRunner::UpdateByKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            DirectHandle_Object::new_Smi(value1_updated),
            details1_updated,
        );
        TestSequence_RuntimeTestRunner::CheckDataAtKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            *kIndexUnknown.p(),
            optional_Handle_Object::new_Handle_Smi_ref_0(value1_updated),
            optional_PropertyDetails::new_PropertyDetails_ref_0(details1_updated),
        );
        TestSequence_RuntimeTestRunner::CheckDataAtKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            *kIndexUnknown.p(),
            optional_Handle_Object::new_Handle_Smi_ref_0(value2),
            optional_PropertyDetails::new_PropertyDetails_ref_0(details2),
        );
        TestSequence_RuntimeTestRunner::UpdateByKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            DirectHandle_Object::new_String_(value2_updated),
            details2_updated,
        );
        TestSequence_RuntimeTestRunner::CheckDataAtKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            *kIndexUnknown.p(),
            optional_Handle_Object::new_Handle_Smi_ref_0(value1_updated),
            optional_PropertyDetails::new_PropertyDetails_ref_0(details1_updated),
        );
        TestSequence_RuntimeTestRunner::CheckDataAtKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            *kIndexUnknown.p(),
            optional_Handle_Object::new_Handle_String__ref_0(value2_updated),
            optional_PropertyDetails::new_PropertyDetails_ref_0(details2_updated),
        );
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(4),
            optional_u32::new_i32_0(2),
            optional_u32::new_i32_0(0),
        );
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestSimpleDelete(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_c089b(
                t_1.p(),
                SharedSwissTableTests_CSATestRunner_TestSimpleDelete_Lambda { _empty: 0 },
            );
            TestSequence_CSATestRunner::WithInitialCapacity(isolate, 4, t_1.live());
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestSimpleDelete(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_f51c6(
                t_1.p(),
                SharedSwissTableTests_RuntimeTestRunner_TestSimpleDelete_Lambda { _empty: 0 },
            );
            TestSequence_RuntimeTestRunner::WithInitialCapacity(isolate, 4, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestSimpleDelete_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestSimpleDelete_Lambda {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestSimpleDelete_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        let key1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        let details1 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence_CSATestRunner::Add_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            DirectHandle_Object::new_String__DirectHandle_String_(value1),
            details1,
        );
        let key2 =
            DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(Isolate::factory((*s).isolate), allocation_type::kOld));
        let value2 = handle_Smi(Smi::FromInt(123), (*s).isolate);
        let details2 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence_CSATestRunner::Add_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            DirectHandle_Object::new_Smi(value2),
            details2,
        );
        TestSequence_CSATestRunner::DeleteByKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
        );
        TestSequence_CSATestRunner::CheckKeyAbsent_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
        );
        TestSequence_CSATestRunner::CheckDataAtKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            *kIndexUnknown.p(),
            optional_Handle_Object::new_Handle_Smi_ref_0(value2),
            optional_PropertyDetails::new_PropertyDetails_ref_0(details2),
        );
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(4),
            optional_u32::new_i32_0(1),
            optional_u32::new_i32_0(1),
        );
        TestSequence_CSATestRunner::DeleteByKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
        );
        TestSequence_CSATestRunner::CheckKeyAbsent_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
        );
        TestSequence_CSATestRunner::CheckKeyAbsent_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
        );
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(4),
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
        );
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestSimpleDelete_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        let key1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory((*s).isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        let details1 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence_RuntimeTestRunner::Add_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            DirectHandle_Object::new_String__DirectHandle_String_(value1),
            details1,
        );
        let key2 =
            DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(Isolate::factory((*s).isolate), allocation_type::kOld));
        let value2 = handle_Smi(Smi::FromInt(123), (*s).isolate);
        let details2 = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            DONT_DELETE,
            property_cell_type::kNoCell,
            0,
        );
        TestSequence_RuntimeTestRunner::Add_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            DirectHandle_Object::new_Smi(value2),
            details2,
        );
        TestSequence_RuntimeTestRunner::DeleteByKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
        );
        TestSequence_RuntimeTestRunner::CheckKeyAbsent_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
        );
        TestSequence_RuntimeTestRunner::CheckDataAtKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            *kIndexUnknown.p(),
            optional_Handle_Object::new_Handle_Smi_ref_0(value2),
            optional_PropertyDetails::new_PropertyDetails_ref_0(details2),
        );
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(4),
            optional_u32::new_i32_0(1),
            optional_u32::new_i32_0(1),
        );
        TestSequence_RuntimeTestRunner::DeleteByKey_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
        );
        TestSequence_RuntimeTestRunner::CheckKeyAbsent_DirectHandle_Name(
            s,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
        );
        TestSequence_RuntimeTestRunner::CheckKeyAbsent_DirectHandle_Name(
            s,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
        );
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(4),
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
        );
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestAddAtBoundaries(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_5408c(
                t_1.p(),
                SharedSwissTableTests_CSATestRunner_TestAddAtBoundaries_Lambda { _empty: 0 },
            );
            TestSequence_CSATestRunner::WithAllInterestingInitialCapacities(isolate, t_1.live());
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestAddAtBoundaries(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_d9c9e(
                t_1.p(),
                SharedSwissTableTests_RuntimeTestRunner_TestAddAtBoundaries_Lambda { _empty: 0 },
            );
            TestSequence_RuntimeTestRunner::WithAllInterestingInitialCapacities(isolate, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestAddAtBoundaries_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestAddAtBoundaries_Lambda {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestAddAtBoundaries_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        SharedSwissTableTests_CSATestRunner::AddAtBoundaries(s);
        let capacity = (*s).initial_capacity;
        let mut boundary_indices = rt::room!(vector_u32);
        TestSequence_CSATestRunner::boundary_indices(&raw mut boundary_indices, capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let size = vector_u32::size(&raw const boundary_indices) as u32;
        let mut count: i32 = 0;
        for index in rt::values(
            vector_u32::begin(&raw mut boundary_indices).__i_,
            vector_u32::end(&raw mut boundary_indices).__i_,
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
            let details = SharedSwissTableTests_CSATestRunner::distinct_details(count, 0);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, optional_string);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(
                    index.wrapping_add(SharedSwissTableTests_CSATestRunner::kBigModulus),
                ));
                (*v_4).h2_override = FakeH2Opt::new();
                TestSequence_CSATestRunner::CheckDataAtKey(
                    s,
                    t_3.live(),
                    optional_InternalIndex::new_InternalIndex_0(InternalIndex::new(index as usize)),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_5.p(), &raw mut value);
                        t_5.live()
                    },
                    optional_PropertyDetails::new_PropertyDetails_ref_0(details),
                );
            }
        }
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(capacity),
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(size),
            optional_u32::new_i32_0(0),
        );
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestAddAtBoundaries_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        SharedSwissTableTests_RuntimeTestRunner::AddAtBoundaries(s);
        let capacity = (*s).initial_capacity;
        let mut boundary_indices = rt::room!(vector_u32);
        TestSequence_RuntimeTestRunner::boundary_indices(&raw mut boundary_indices, capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let size = vector_u32::size(&raw const boundary_indices) as u32;
        let mut count: i32 = 0;
        for index in rt::values(
            vector_u32::begin(&raw mut boundary_indices).__i_,
            vector_u32::end(&raw mut boundary_indices).__i_,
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
            let details = SharedSwissTableTests_RuntimeTestRunner::distinct_details(count, 0);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, optional_string);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(
                    index.wrapping_add(SharedSwissTableTests_RuntimeTestRunner::kBigModulus),
                ));
                (*v_4).h2_override = FakeH2Opt::new();
                TestSequence_RuntimeTestRunner::CheckDataAtKey(
                    s,
                    t_3.live(),
                    optional_InternalIndex::new_InternalIndex_0(InternalIndex::new(index as usize)),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_5.p(), &raw mut value);
                        t_5.live()
                    },
                    optional_PropertyDetails::new_PropertyDetails_ref_0(details),
                );
            }
        }
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(capacity),
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(size),
            optional_u32::new_i32_0(0),
        );
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestUpdateAtBoundaries(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_46aa1(
                t_1.p(),
                SharedSwissTableTests_CSATestRunner_TestUpdateAtBoundaries_Lambda { _empty: 0 },
            );
            TestSequence_CSATestRunner::WithAllInterestingInitialCapacities(isolate, t_1.live());
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestUpdateAtBoundaries(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_fb17f(
                t_1.p(),
                SharedSwissTableTests_RuntimeTestRunner_TestUpdateAtBoundaries_Lambda { _empty: 0 },
            );
            TestSequence_RuntimeTestRunner::WithAllInterestingInitialCapacities(isolate, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestUpdateAtBoundaries_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestUpdateAtBoundaries_Lambda {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestUpdateAtBoundaries_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        SharedSwissTableTests_CSATestRunner::AddAtBoundaries(s);
        let capacity = (*s).initial_capacity;
        let mut boundary_indices = rt::room!(vector_u32);
        TestSequence_CSATestRunner::boundary_indices(&raw mut boundary_indices, capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let size = vector_u32::size(&raw const boundary_indices) as i32;
        let mut count: i32 = 0;
        for index in rt::values(
            vector_u32::begin(&raw mut boundary_indices).__i_,
            vector_u32::end(&raw mut boundary_indices).__i_,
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
            let details = SharedSwissTableTests_CSATestRunner::distinct_details(count, size);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, string);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(
                    index.wrapping_add(SharedSwissTableTests_CSATestRunner::kBigModulus),
                ));
                (*v_4).h2_override = FakeH2Opt::new();
                TestSequence_CSATestRunner::UpdateByKey(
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
            vector_u32::begin(&raw mut boundary_indices).__i_,
            vector_u32::end(&raw mut boundary_indices).__i_,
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
            let details = SharedSwissTableTests_CSATestRunner::distinct_details(count, size);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_8, Key);
                rt::temp!(t_10, optional_string);
                let v_9 = t_8.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_9).str_, &raw const key);
                (*v_9).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(
                    index.wrapping_add(SharedSwissTableTests_CSATestRunner::kBigModulus),
                ));
                (*v_9).h2_override = FakeH2Opt::new();
                TestSequence_CSATestRunner::CheckDataAtKey(
                    s,
                    t_8.live(),
                    optional_InternalIndex::new_InternalIndex_0(InternalIndex::new(index as usize)),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_10.p(), &raw mut value);
                        t_10.live()
                    },
                    optional_PropertyDetails::new_PropertyDetails_ref_0(details),
                );
            }
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestUpdateAtBoundaries_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        SharedSwissTableTests_RuntimeTestRunner::AddAtBoundaries(s);
        let capacity = (*s).initial_capacity;
        let mut boundary_indices = rt::room!(vector_u32);
        TestSequence_RuntimeTestRunner::boundary_indices(&raw mut boundary_indices, capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let size = vector_u32::size(&raw const boundary_indices) as i32;
        let mut count: i32 = 0;
        for index in rt::values(
            vector_u32::begin(&raw mut boundary_indices).__i_,
            vector_u32::end(&raw mut boundary_indices).__i_,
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
            let details = SharedSwissTableTests_RuntimeTestRunner::distinct_details(count, size);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, string);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(
                    index.wrapping_add(SharedSwissTableTests_RuntimeTestRunner::kBigModulus),
                ));
                (*v_4).h2_override = FakeH2Opt::new();
                TestSequence_RuntimeTestRunner::UpdateByKey(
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
            vector_u32::begin(&raw mut boundary_indices).__i_,
            vector_u32::end(&raw mut boundary_indices).__i_,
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
            let details = SharedSwissTableTests_RuntimeTestRunner::distinct_details(count, size);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_8, Key);
                rt::temp!(t_10, optional_string);
                let v_9 = t_8.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_9).str_, &raw const key);
                (*v_9).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(
                    index.wrapping_add(SharedSwissTableTests_RuntimeTestRunner::kBigModulus),
                ));
                (*v_9).h2_override = FakeH2Opt::new();
                TestSequence_RuntimeTestRunner::CheckDataAtKey(
                    s,
                    t_8.live(),
                    optional_InternalIndex::new_InternalIndex_0(InternalIndex::new(index as usize)),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_10.p(), &raw mut value);
                        t_10.live()
                    },
                    optional_PropertyDetails::new_PropertyDetails_ref_0(details),
                );
            }
        }
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestDeleteAtBoundaries(isolate: *mut Isolate) {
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
            {
                rt::large_temp!(t_1, __Cr_function_fn_e37d6);
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_cb91a(
                    t_1.p(),
                    SharedSwissTableTests_CSATestRunner_TestDeleteAtBoundaries_Lambda { i: &raw mut i },
                );
                TestSequence_CSATestRunner::WithAllInterestingInitialCapacities(isolate, t_1.live());
            }
            i = i.wrapping_add(1);
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestDeleteAtBoundaries(isolate: *mut Isolate) {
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
            {
                rt::large_temp!(t_1, __Cr_function_fn_b5f4b);
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_b5dc5(
                    t_1.p(),
                    SharedSwissTableTests_RuntimeTestRunner_TestDeleteAtBoundaries_Lambda { i: &raw mut i },
                );
                TestSequence_RuntimeTestRunner::WithAllInterestingInitialCapacities(isolate, t_1.live());
            }
            i = i.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestDeleteAtBoundaries_Lambda {
    pub i: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestDeleteAtBoundaries_Lambda {
    pub i: *mut u32,
}

impl SharedSwissTableTests_CSATestRunner_TestDeleteAtBoundaries_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        let mut boundary_indices = rt::room!(vector_u32);
        TestSequence_CSATestRunner::boundary_indices(&raw mut boundary_indices, (*s).initial_capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let number_of_entries = vector_u32::size(&raw const boundary_indices) as u32;
        if *(*this).i >= number_of_entries {
            // Nothing to do.
            return;
        }
        SharedSwissTableTests_CSATestRunner::AddAtBoundaries(s);
        let entry_to_delete = *vector_u32::op_index(&raw mut boundary_indices, *(*this).i as usize);
        let h1: u32 = entry_to_delete.wrapping_add(SharedSwissTableTests_CSATestRunner::kBigModulus);
        // We know that the key in question was added at bucket
        // |entry_to_delete| by AddAtBoundaries.
        let mut key = rt::room!(Key);
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key.str_, c"k".as_ptr(), {
                to_string_u32(t_1.p(), entry_to_delete);
                t_1.live()
            });
            key.h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
            key.h2_override = FakeH2Opt::new();
        }
        let _key = rt::guard(&raw mut key);
        TestSequence_CSATestRunner::DeleteByKey(s, &raw const key);
        TestSequence_CSATestRunner::CheckKeyAbsent(s, &raw const key);
        // Account for the fact that a shrink-on-delete may have happened.
        let expected_capacity: u32 = if number_of_entries.wrapping_sub(1) < (*s).initial_capacity / 4 {
            (*s).initial_capacity / 2
        } else {
            (*s).initial_capacity
        };
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(expected_capacity),
            optional_u32::new_u32_0(number_of_entries.wrapping_sub(1)),
            optional_u32::new(),
        );
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestDeleteAtBoundaries_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        let mut boundary_indices = rt::room!(vector_u32);
        TestSequence_RuntimeTestRunner::boundary_indices(&raw mut boundary_indices, (*s).initial_capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let number_of_entries = vector_u32::size(&raw const boundary_indices) as u32;
        if *(*this).i >= number_of_entries {
            // Nothing to do.
            return;
        }
        SharedSwissTableTests_RuntimeTestRunner::AddAtBoundaries(s);
        let entry_to_delete = *vector_u32::op_index(&raw mut boundary_indices, *(*this).i as usize);
        let h1: u32 = entry_to_delete.wrapping_add(SharedSwissTableTests_RuntimeTestRunner::kBigModulus);
        // We know that the key in question was added at bucket
        // |entry_to_delete| by AddAtBoundaries.
        let mut key = rt::room!(Key);
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut key.str_, c"k".as_ptr(), {
                to_string_u32(t_1.p(), entry_to_delete);
                t_1.live()
            });
            key.h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
            key.h2_override = FakeH2Opt::new();
        }
        let _key = rt::guard(&raw mut key);
        TestSequence_RuntimeTestRunner::DeleteByKey(s, &raw const key);
        TestSequence_RuntimeTestRunner::CheckKeyAbsent(s, &raw const key);
        // Account for the fact that a shrink-on-delete may have happened.
        let expected_capacity: u32 = if number_of_entries.wrapping_sub(1) < (*s).initial_capacity / 4 {
            (*s).initial_capacity / 2
        } else {
            (*s).initial_capacity
        };
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(expected_capacity),
            optional_u32::new_u32_0(number_of_entries.wrapping_sub(1)),
            optional_u32::new(),
        );
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestOverwritePresentAtBoundaries(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_0ac5e(
                t_1.p(),
                SharedSwissTableTests_CSATestRunner_TestOverwritePresentAtBoundaries_Lambda { _empty: 0 },
            );
            TestSequence_CSATestRunner::WithAllInterestingInitialCapacities(isolate, t_1.live());
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestOverwritePresentAtBoundaries(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_fbcf2(
                t_1.p(),
                SharedSwissTableTests_RuntimeTestRunner_TestOverwritePresentAtBoundaries_Lambda { _empty: 0 },
            );
            TestSequence_RuntimeTestRunner::WithAllInterestingInitialCapacities(isolate, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestOverwritePresentAtBoundaries_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestOverwritePresentAtBoundaries_Lambda {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestOverwritePresentAtBoundaries_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        SharedSwissTableTests_CSATestRunner::AddAtBoundaries(s);
        let capacity = (*s).initial_capacity;
        let mut boundary_indices = rt::room!(vector_u32);
        TestSequence_CSATestRunner::boundary_indices(&raw mut boundary_indices, capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let mut keys = vector_string::__Cr_new_5aa64();
        let _keys = rt::guard(&raw mut keys);
        let mut values = vector_string::__Cr_new_5aa64();
        let _values = rt::guard(&raw mut values);
        let mut details = vector_PropertyDetails::new();
        let _details = rt::guard(&raw mut details);
        let mut count: i32 = 0;
        for index in rt::values(
            vector_u32::begin(&raw mut boundary_indices).__i_,
            vector_u32::end(&raw mut boundary_indices).__i_,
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
            let d = SharedSwissTableTests_CSATestRunner::distinct_details(count, 0);
            count = count.wrapping_add(1);
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut keys, &raw const key);
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut values, &raw const value);
            vector_PropertyDetails::push_back(&raw mut details, &raw const d);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, optional_string);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(
                    index.wrapping_add(SharedSwissTableTests_CSATestRunner::kBigModulus),
                ));
                (*v_4).h2_override = FakeH2Opt::new();
                TestSequence_CSATestRunner::Add(
                    s,
                    t_3.live(),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_5.p(), &raw mut value);
                        t_5.live()
                    },
                    optional_PropertyDetails::new_PropertyDetails_ref_0(d),
                );
            }
        }
        count = 0;
        for entry in rt::values(
            vector_u32::begin(&raw mut boundary_indices).__i_,
            vector_u32::end(&raw mut boundary_indices).__i_,
        ) {
            let mut key = rt::room!(string);
            string::__Cr_ctor_string_ref_366d5(
                &raw mut key,
                vector_string::__Cr_op_index_usize_63c67(&raw mut keys, count as usize),
            );
            let _key_2 = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            string::__Cr_ctor_string_ref_366d5(
                &raw mut value,
                vector_string::__Cr_op_index_usize_63c67(&raw mut values, count as usize),
            );
            let _value_2 = rt::guard(&raw mut value);
            let d = *vector_PropertyDetails::op_index(&raw mut details, count as usize);
            // We don't know the indices where the new entries will land.
            {
                rt::temp!(t_6, Key);
                rt::temp!(t_8, optional_string);
                let v_7 = t_6.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_7).str_, &raw const key);
                (*v_7).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(
                    entry.wrapping_add(SharedSwissTableTests_CSATestRunner::kBigModulus),
                ));
                (*v_7).h2_override = FakeH2Opt::new();
                TestSequence_CSATestRunner::CheckDataAtKey(
                    s,
                    t_6.live(),
                    optional_InternalIndex::new(),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_8.p(), &raw mut value);
                        t_8.live()
                    },
                    optional_PropertyDetails::new_PropertyDetails_ref_0(d),
                );
            }
            count = count.wrapping_add(1);
        }
        // The entries added by AddAtBoundaries must also still be there, at their
        // original indices.
        count = 0;
        for index in rt::values(
            vector_u32::begin(&raw mut boundary_indices).__i_,
            vector_u32::end(&raw mut boundary_indices).__i_,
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
            let detail = *vector_PropertyDetails::at(distinct_property_details.p(), count as usize);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_11, Key);
                rt::temp!(t_13, optional_string);
                let v_12 = t_11.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_12).str_, &raw const key);
                (*v_12).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(
                    index.wrapping_add(SharedSwissTableTests_CSATestRunner::kBigModulus),
                ));
                (*v_12).h2_override = FakeH2Opt::new();
                TestSequence_CSATestRunner::CheckDataAtKey(
                    s,
                    t_11.live(),
                    optional_InternalIndex::new_InternalIndex_0(InternalIndex::new(index as usize)),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_13.p(), &raw mut value);
                        t_13.live()
                    },
                    optional_PropertyDetails::new_PropertyDetails_ref_0(detail),
                );
            }
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestOverwritePresentAtBoundaries_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        SharedSwissTableTests_RuntimeTestRunner::AddAtBoundaries(s);
        let capacity = (*s).initial_capacity;
        let mut boundary_indices = rt::room!(vector_u32);
        TestSequence_RuntimeTestRunner::boundary_indices(&raw mut boundary_indices, capacity);
        let _boundary_indices = rt::guard(&raw mut boundary_indices);
        let mut keys = vector_string::__Cr_new_5aa64();
        let _keys = rt::guard(&raw mut keys);
        let mut values = vector_string::__Cr_new_5aa64();
        let _values = rt::guard(&raw mut values);
        let mut details = vector_PropertyDetails::new();
        let _details = rt::guard(&raw mut details);
        let mut count: i32 = 0;
        for index in rt::values(
            vector_u32::begin(&raw mut boundary_indices).__i_,
            vector_u32::end(&raw mut boundary_indices).__i_,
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
            let d = SharedSwissTableTests_RuntimeTestRunner::distinct_details(count, 0);
            count = count.wrapping_add(1);
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut keys, &raw const key);
            vector_string::__Cr_push_back_string_ref_ccded(&raw mut values, &raw const value);
            vector_PropertyDetails::push_back(&raw mut details, &raw const d);
            {
                rt::temp!(t_3, Key);
                rt::temp!(t_5, optional_string);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(
                    index.wrapping_add(SharedSwissTableTests_RuntimeTestRunner::kBigModulus),
                ));
                (*v_4).h2_override = FakeH2Opt::new();
                TestSequence_RuntimeTestRunner::Add(
                    s,
                    t_3.live(),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_5.p(), &raw mut value);
                        t_5.live()
                    },
                    optional_PropertyDetails::new_PropertyDetails_ref_0(d),
                );
            }
        }
        count = 0;
        for entry in rt::values(
            vector_u32::begin(&raw mut boundary_indices).__i_,
            vector_u32::end(&raw mut boundary_indices).__i_,
        ) {
            let mut key = rt::room!(string);
            string::__Cr_ctor_string_ref_366d5(
                &raw mut key,
                vector_string::__Cr_op_index_usize_63c67(&raw mut keys, count as usize),
            );
            let _key_2 = rt::guard(&raw mut key);
            let mut value = rt::room!(string);
            string::__Cr_ctor_string_ref_366d5(
                &raw mut value,
                vector_string::__Cr_op_index_usize_63c67(&raw mut values, count as usize),
            );
            let _value_2 = rt::guard(&raw mut value);
            let d = *vector_PropertyDetails::op_index(&raw mut details, count as usize);
            // We don't know the indices where the new entries will land.
            {
                rt::temp!(t_6, Key);
                rt::temp!(t_8, optional_string);
                let v_7 = t_6.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_7).str_, &raw const key);
                (*v_7).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(
                    entry.wrapping_add(SharedSwissTableTests_RuntimeTestRunner::kBigModulus),
                ));
                (*v_7).h2_override = FakeH2Opt::new();
                TestSequence_RuntimeTestRunner::CheckDataAtKey(
                    s,
                    t_6.live(),
                    optional_InternalIndex::new(),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_8.p(), &raw mut value);
                        t_8.live()
                    },
                    optional_PropertyDetails::new_PropertyDetails_ref_0(d),
                );
            }
            count = count.wrapping_add(1);
        }
        // The entries added by AddAtBoundaries must also still be there, at their
        // original indices.
        count = 0;
        for index in rt::values(
            vector_u32::begin(&raw mut boundary_indices).__i_,
            vector_u32::end(&raw mut boundary_indices).__i_,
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
            let detail = *vector_PropertyDetails::at(distinct_property_details.p(), count as usize);
            count = count.wrapping_add(1);
            {
                rt::temp!(t_11, Key);
                rt::temp!(t_13, optional_string);
                let v_12 = t_11.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_12).str_, &raw const key);
                (*v_12).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(
                    index.wrapping_add(SharedSwissTableTests_RuntimeTestRunner::kBigModulus),
                ));
                (*v_12).h2_override = FakeH2Opt::new();
                TestSequence_RuntimeTestRunner::CheckDataAtKey(
                    s,
                    t_11.live(),
                    optional_InternalIndex::new_InternalIndex_0(InternalIndex::new(index as usize)),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_13.p(), &raw mut value);
                        t_13.live()
                    },
                    optional_PropertyDetails::new_PropertyDetails_ref_0(detail),
                );
            }
        }
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestEmpty(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            let mut t_3 = rt::room!([u32; 1]);
            rt::temp!(t_1, vector_u32);
            rt::large_temp!(t_2, __Cr_function_fn_e37d6);
            vector_u32::ctor_initializer_list_u32(
                t_1.p(),
                initializer_list_u32 {
                    __begin_: {
                        t_3 = [0];
                        &raw const t_3
                    } as *const u32,
                    __size_: 1,
                },
            );
            TestSequence_CSATestRunner::WithInitialCapacities(isolate, t_1.live(), {
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_34809(
                    t_2.p(),
                    SharedSwissTableTests_CSATestRunner_TestEmpty_Lambda_457 { _empty: 0 },
                );
                t_2.live()
            });
        }
        {
            let mut t_6 = rt::room!([u32; 1]);
            rt::temp!(t_4, vector_u32);
            rt::large_temp!(t_5, __Cr_function_fn_e37d6);
            vector_u32::ctor_initializer_list_u32(
                t_4.p(),
                initializer_list_u32 {
                    __begin_: {
                        t_6 = [0];
                        &raw const t_6
                    } as *const u32,
                    __size_: 1,
                },
            );
            TestSequence_CSATestRunner::WithInitialCapacities(isolate, t_4.live(), {
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_4a2db(
                    t_5.p(),
                    SharedSwissTableTests_CSATestRunner_TestEmpty_Lambda_462 { _empty: 0 },
                );
                t_5.live()
            });
        }
        {
            rt::large_temp!(t_7, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_3d314(
                t_7.p(),
                SharedSwissTableTests_CSATestRunner_TestEmpty_Lambda_473 { _empty: 0 },
            );
            TestSequence_CSATestRunner::WithInitialCapacity(isolate, 0, t_7.live());
        }
        // Inplace rehashing and shrinking don't have CSA versions.
        if TestSequence_CSATestRunner::IsRuntimeTest() {
            {
                rt::large_temp!(t_8, __Cr_function_fn_e37d6);
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_914f9(
                    t_8.p(),
                    SharedSwissTableTests_CSATestRunner_TestEmpty_Lambda_477 { _empty: 0 },
                );
                TestSequence_CSATestRunner::WithInitialCapacity(isolate, 0, t_8.live());
            }
            {
                rt::large_temp!(t_9, __Cr_function_fn_e37d6);
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_28b48(
                    t_9.p(),
                    SharedSwissTableTests_CSATestRunner_TestEmpty_Lambda_483 { _empty: 0 },
                );
                TestSequence_CSATestRunner::WithInitialCapacity(isolate, 0, t_9.live());
            }
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestEmpty(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            let mut t_3 = rt::room!([u32; 1]);
            rt::temp!(t_1, vector_u32);
            rt::large_temp!(t_2, __Cr_function_fn_b5f4b);
            vector_u32::ctor_initializer_list_u32(
                t_1.p(),
                initializer_list_u32 {
                    __begin_: {
                        t_3 = [0];
                        &raw const t_3
                    } as *const u32,
                    __size_: 1,
                },
            );
            TestSequence_RuntimeTestRunner::WithInitialCapacities(isolate, t_1.live(), {
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_a091d(
                    t_2.p(),
                    SharedSwissTableTests_RuntimeTestRunner_TestEmpty_Lambda_457 { _empty: 0 },
                );
                t_2.live()
            });
        }
        {
            let mut t_6 = rt::room!([u32; 1]);
            rt::temp!(t_4, vector_u32);
            rt::large_temp!(t_5, __Cr_function_fn_b5f4b);
            vector_u32::ctor_initializer_list_u32(
                t_4.p(),
                initializer_list_u32 {
                    __begin_: {
                        t_6 = [0];
                        &raw const t_6
                    } as *const u32,
                    __size_: 1,
                },
            );
            TestSequence_RuntimeTestRunner::WithInitialCapacities(isolate, t_4.live(), {
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_115c6(
                    t_5.p(),
                    SharedSwissTableTests_RuntimeTestRunner_TestEmpty_Lambda_462 { _empty: 0 },
                );
                t_5.live()
            });
        }
        {
            rt::large_temp!(t_7, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_ea798(
                t_7.p(),
                SharedSwissTableTests_RuntimeTestRunner_TestEmpty_Lambda_473 { _empty: 0 },
            );
            TestSequence_RuntimeTestRunner::WithInitialCapacity(isolate, 0, t_7.live());
        }
        // Inplace rehashing and shrinking don't have CSA versions.
        if TestSequence_RuntimeTestRunner::IsRuntimeTest() {
            {
                rt::large_temp!(t_8, __Cr_function_fn_b5f4b);
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_d44bf(
                    t_8.p(),
                    SharedSwissTableTests_RuntimeTestRunner_TestEmpty_Lambda_477 { _empty: 0 },
                );
                TestSequence_RuntimeTestRunner::WithInitialCapacity(isolate, 0, t_8.live());
            }
            {
                rt::large_temp!(t_9, __Cr_function_fn_b5f4b);
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_f7e9e(
                    t_9.p(),
                    SharedSwissTableTests_RuntimeTestRunner_TestEmpty_Lambda_483 { _empty: 0 },
                );
                TestSequence_RuntimeTestRunner::WithInitialCapacity(isolate, 0, t_9.live());
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestEmpty_Lambda_457 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestEmpty_Lambda_457 {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestEmpty_Lambda_457 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        // FindEntry on empty table succeeds.
        {
            rt::temp!(t_1, Key);
            let v_2 = t_1.p();
            string::ctor_0(&raw mut (*v_2).str_, c"some non-existing key".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_2).h1_override = FakeH1Opt::new();
            (*v_2).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::CheckKeyAbsent(s, t_1.live());
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestEmpty_Lambda_457 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        // FindEntry on empty table succeeds.
        {
            rt::temp!(t_1, Key);
            let v_2 = t_1.p();
            string::ctor_0(&raw mut (*v_2).str_, c"some non-existing key".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_2).h1_override = FakeH1Opt::new();
            (*v_2).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::CheckKeyAbsent(s, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestEmpty_Lambda_462 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestEmpty_Lambda_462 {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestEmpty_Lambda_462 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        let d = PropertyDetails::Empty(property_cell_type::kNoCell);
        // Adding to empty table causes resize.
        {
            rt::temp!(t_1, Key);
            rt::temp!(t_3, optional_string);
            let v_2 = t_1.p();
            string::ctor_0(&raw mut (*v_2).str_, c"some key".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_2).h1_override = FakeH1Opt::new();
            (*v_2).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::Add(
                s,
                t_1.live(),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_fd2b3(
                        t_3.p(),
                        c"some value".as_ptr() as *const [i8; 11],
                    );
                    t_3.live()
                },
                optional_PropertyDetails::new_PropertyDetails_ref_0(d),
            );
        }
        {
            rt::temp!(t_4, Key);
            rt::temp!(t_6, optional_string);
            let v_5 = t_4.p();
            string::ctor_0(&raw mut (*v_5).str_, c"some key".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_5).h1_override = FakeH1Opt::new();
            (*v_5).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::CheckDataAtKey(
                s,
                t_4.live(),
                *kIndexUnknown.p(),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_fd2b3(
                        t_6.p(),
                        c"some value".as_ptr() as *const [i8; 11],
                    );
                    t_6.live()
                },
                optional_PropertyDetails::new_PropertyDetails_ref_0(d),
            );
        }
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f(SwissNameDictionary::kInitialCapacity),
            optional_u32::new_i32_0(1),
            optional_u32::new_i32_0(0),
        );
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestEmpty_Lambda_462 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        let d = PropertyDetails::Empty(property_cell_type::kNoCell);
        // Adding to empty table causes resize.
        {
            rt::temp!(t_1, Key);
            rt::temp!(t_3, optional_string);
            let v_2 = t_1.p();
            string::ctor_0(&raw mut (*v_2).str_, c"some key".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_2).h1_override = FakeH1Opt::new();
            (*v_2).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::Add(
                s,
                t_1.live(),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_fd2b3(
                        t_3.p(),
                        c"some value".as_ptr() as *const [i8; 11],
                    );
                    t_3.live()
                },
                optional_PropertyDetails::new_PropertyDetails_ref_0(d),
            );
        }
        {
            rt::temp!(t_4, Key);
            rt::temp!(t_6, optional_string);
            let v_5 = t_4.p();
            string::ctor_0(&raw mut (*v_5).str_, c"some key".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_5).h1_override = FakeH1Opt::new();
            (*v_5).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::CheckDataAtKey(
                s,
                t_4.live(),
                *kIndexUnknown.p(),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_fd2b3(
                        t_6.p(),
                        c"some value".as_ptr() as *const [i8; 11],
                    );
                    t_6.live()
                },
                optional_PropertyDetails::new_PropertyDetails_ref_0(d),
            );
        }
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f(SwissNameDictionary::kInitialCapacity),
            optional_u32::new_i32_0(1),
            optional_u32::new_i32_0(0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestEmpty_Lambda_473 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestEmpty_Lambda_473 {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestEmpty_Lambda_473 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        TestSequence_CSATestRunner::CheckEnumerationOrder(s, &rt::scoped(vector_string::__Cr_new_5aa64()).0);
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestEmpty_Lambda_473 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        TestSequence_RuntimeTestRunner::CheckEnumerationOrder(s, &rt::scoped(vector_string::__Cr_new_5aa64()).0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestEmpty_Lambda_477 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestEmpty_Lambda_477 {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestEmpty_Lambda_477 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        TestSequence_CSATestRunner::RehashInplace(s);
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
        );
        TestSequence_CSATestRunner::VerifyHeap(s);
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestEmpty_Lambda_477 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        TestSequence_RuntimeTestRunner::RehashInplace(s);
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
        );
        TestSequence_RuntimeTestRunner::VerifyHeap(s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestEmpty_Lambda_483 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestEmpty_Lambda_483 {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestEmpty_Lambda_483 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        TestSequence_CSATestRunner::Shrink(s);
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
        );
        TestSequence_CSATestRunner::VerifyHeap(s);
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestEmpty_Lambda_483 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        TestSequence_RuntimeTestRunner::Shrink(s);
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
        );
        TestSequence_RuntimeTestRunner::VerifyHeap(s);
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestResize1(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_cdf01(
                t_1.p(),
                SharedSwissTableTests_CSATestRunner_TestResize1_Lambda { _empty: 0 },
            );
            TestSequence_CSATestRunner::WithInitialCapacity(isolate, 0, t_1.live());
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestResize1(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_75580(
                t_1.p(),
                SharedSwissTableTests_RuntimeTestRunner_TestResize1_Lambda { _empty: 0 },
            );
            TestSequence_RuntimeTestRunner::WithInitialCapacity(isolate, 0, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestResize1_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestResize1_Lambda {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestResize1_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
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
                    rt::temp!(t_5, optional_string);
                    let v_4 = t_3.p();
                    string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                    (*v_4).h1_override = FakeH1Opt::new();
                    (*v_4).h2_override = FakeH2Opt::new();
                    TestSequence_CSATestRunner::Add(
                        s,
                        t_3.live(),
                        {
                            optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_5.p(), &raw mut value);
                            t_5.live()
                        },
                        optional_PropertyDetails::new_PropertyDetails_0(
                            SharedSwissTableTests_CSATestRunner::distinct_details(i, offset),
                        ),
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
                        (*v_8).h1_override = FakeH1Opt::new();
                        (*v_8).h2_override = FakeH2Opt::new();
                        TestSequence_CSATestRunner::DeleteByKey(s, t_7.live());
                    }
                    deleted = deleted.wrapping_add(1);
                }
                i = i.wrapping_add(2);
            }
            TestSequence_CSATestRunner::CheckCounts(
                s,
                *kNoUint32.p(),
                optional_u32::new_u32_0(added.wrapping_sub(deleted)),
                *kNoUint32.p(),
            );
            offset = offset.wrapping_add(count);
            exponent = exponent.wrapping_add(1);
        }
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
                    rt::temp!(t_13, optional_string);
                    let v_12 = t_11.p();
                    string::__Cr_ctor_string_ref_366d5(&raw mut (*v_12).str_, &raw const key);
                    (*v_12).h1_override = FakeH1Opt::new();
                    (*v_12).h2_override = FakeH2Opt::new();
                    TestSequence_CSATestRunner::CheckDataAtKey(
                        s,
                        t_11.live(),
                        *kIndexUnknown.p(),
                        {
                            optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_13.p(), &raw mut value);
                            t_13.live()
                        },
                        optional_PropertyDetails::new_PropertyDetails_0(
                            SharedSwissTableTests_CSATestRunner::distinct_details(i, 0),
                        ),
                    );
                }
            }
            i = i.wrapping_add(2);
        }
        TestSequence_CSATestRunner::VerifyHeap(s);
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestResize1_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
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
                    rt::temp!(t_5, optional_string);
                    let v_4 = t_3.p();
                    string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                    (*v_4).h1_override = FakeH1Opt::new();
                    (*v_4).h2_override = FakeH2Opt::new();
                    TestSequence_RuntimeTestRunner::Add(
                        s,
                        t_3.live(),
                        {
                            optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_5.p(), &raw mut value);
                            t_5.live()
                        },
                        optional_PropertyDetails::new_PropertyDetails_0(
                            SharedSwissTableTests_RuntimeTestRunner::distinct_details(i, offset),
                        ),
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
                        (*v_8).h1_override = FakeH1Opt::new();
                        (*v_8).h2_override = FakeH2Opt::new();
                        TestSequence_RuntimeTestRunner::DeleteByKey(s, t_7.live());
                    }
                    deleted = deleted.wrapping_add(1);
                }
                i = i.wrapping_add(2);
            }
            TestSequence_RuntimeTestRunner::CheckCounts(
                s,
                *kNoUint32.p(),
                optional_u32::new_u32_0(added.wrapping_sub(deleted)),
                *kNoUint32.p(),
            );
            offset = offset.wrapping_add(count);
            exponent = exponent.wrapping_add(1);
        }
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
                    rt::temp!(t_13, optional_string);
                    let v_12 = t_11.p();
                    string::__Cr_ctor_string_ref_366d5(&raw mut (*v_12).str_, &raw const key);
                    (*v_12).h1_override = FakeH1Opt::new();
                    (*v_12).h2_override = FakeH2Opt::new();
                    TestSequence_RuntimeTestRunner::CheckDataAtKey(
                        s,
                        t_11.live(),
                        *kIndexUnknown.p(),
                        {
                            optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_13.p(), &raw mut value);
                            t_13.live()
                        },
                        optional_PropertyDetails::new_PropertyDetails_0(
                            SharedSwissTableTests_RuntimeTestRunner::distinct_details(i, 0),
                        ),
                    );
                }
            }
            i = i.wrapping_add(2);
        }
        TestSequence_RuntimeTestRunner::VerifyHeap(s);
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestResize2(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            let mut t_3 = rt::room!([u32; 4]);
            rt::temp!(t_1, vector_u32);
            rt::large_temp!(t_2, __Cr_function_fn_e37d6);
            vector_u32::ctor_initializer_list_u32(
                t_1.p(),
                initializer_list_u32 {
                    __begin_: {
                        t_3 = [4, 8, 16, 128];
                        &raw const t_3
                    } as *const u32,
                    __size_: 4,
                },
            );
            TestSequence_CSATestRunner::WithInitialCapacities(isolate, t_1.live(), {
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_066d0(
                    t_2.p(),
                    SharedSwissTableTests_CSATestRunner_TestResize2_Lambda { _empty: 0 },
                );
                t_2.live()
            });
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestResize2(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            let mut t_3 = rt::room!([u32; 4]);
            rt::temp!(t_1, vector_u32);
            rt::large_temp!(t_2, __Cr_function_fn_b5f4b);
            vector_u32::ctor_initializer_list_u32(
                t_1.p(),
                initializer_list_u32 {
                    __begin_: {
                        t_3 = [4, 8, 16, 128];
                        &raw const t_3
                    } as *const u32,
                    __size_: 4,
                },
            );
            TestSequence_RuntimeTestRunner::WithInitialCapacities(isolate, t_1.live(), {
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_1778b(
                    t_2.p(),
                    SharedSwissTableTests_RuntimeTestRunner_TestResize2_Lambda { _empty: 0 },
                );
                t_2.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestResize2_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestResize2_Lambda {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestResize2_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        let count = SwissNameDictionary::MaxUsableCapacity((*s).initial_capacity);
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::ctor_0(t_1.p(), c"resize2".as_ptr(), rt::zeroed!(allocator_i8));
            SharedSwissTableTests_CSATestRunner::AddMultiple(
                s,
                count,
                t_1.live(),
                {
                    string::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                },
                0,
            );
        }
        // No resize:
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f((*s).initial_capacity),
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(count),
            optional_u32::new_i32_0(0),
        );
        {
            rt::temp!(t_3, Key);
            rt::temp!(t_5, optional_string);
            let v_4 = t_3.p();
            string::ctor_0(&raw mut (*v_4).str_, c"key causing resize".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_4).h1_override = FakeH1Opt::new();
            (*v_4).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::Add(
                s,
                t_3.live(),
                {
                    optional_string::__Cr_ctor_optional_string_ref_430f6(t_5.p(), kNoValue.p());
                    t_5.live()
                },
                *kNoDetails.p(),
            );
        }
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::new_u32_0(2u32.wrapping_mul((*s).initial_capacity)),
            optional_u32::new_u32_0(count.wrapping_add(1)),
            optional_u32::new_i32_0(0),
        );
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestResize2_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        let count = SwissNameDictionary::MaxUsableCapacity((*s).initial_capacity);
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::ctor_0(t_1.p(), c"resize2".as_ptr(), rt::zeroed!(allocator_i8));
            SharedSwissTableTests_RuntimeTestRunner::AddMultiple(
                s,
                count,
                t_1.live(),
                {
                    string::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                },
                0,
            );
        }
        // No resize:
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f((*s).initial_capacity),
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(count),
            optional_u32::new_i32_0(0),
        );
        {
            rt::temp!(t_3, Key);
            rt::temp!(t_5, optional_string);
            let v_4 = t_3.p();
            string::ctor_0(&raw mut (*v_4).str_, c"key causing resize".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_4).h1_override = FakeH1Opt::new();
            (*v_4).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::Add(
                s,
                t_3.live(),
                {
                    optional_string::__Cr_ctor_optional_string_ref_430f6(t_5.p(), kNoValue.p());
                    t_5.live()
                },
                *kNoDetails.p(),
            );
        }
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::new_u32_0(2u32.wrapping_mul((*s).initial_capacity)),
            optional_u32::new_u32_0(count.wrapping_add(1)),
            optional_u32::new_i32_0(0),
        );
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestAtFullCapacity(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        // Determine those capacities, allowing 100% max load factor. We trust
        // MaxUsableCapacity to tell us which capacities that are (e.g., 4 and 8),
        // because we tested that function separately elsewhere.
        let mut capacities_allowing_full_utilization = vector_u32::new();
        let _capacities_allowing_full_utilization = rt::guard(&raw mut capacities_allowing_full_utilization);
        let mut c: u32 = SwissNameDictionary::kInitialCapacity;
        while c <= SwissNameDictionary::kGroupWidth {
            if SwissNameDictionary::MaxUsableCapacity(c) == c {
                vector_u32::__Cr_push_back_u32_ref_333f9(&raw mut capacities_allowing_full_utilization, &raw const c);
            }
            c = c.wrapping_mul(2);
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_bb47c(
                t_1.p(),
                SharedSwissTableTests_CSATestRunner_TestAtFullCapacity_Lambda { _empty: 0 },
            );
            TestSequence_CSATestRunner::WithInitialCapacities(
                isolate,
                &raw const capacities_allowing_full_utilization,
                t_1.live(),
            );
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestAtFullCapacity(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        // Determine those capacities, allowing 100% max load factor. We trust
        // MaxUsableCapacity to tell us which capacities that are (e.g., 4 and 8),
        // because we tested that function separately elsewhere.
        let mut capacities_allowing_full_utilization = vector_u32::new();
        let _capacities_allowing_full_utilization = rt::guard(&raw mut capacities_allowing_full_utilization);
        let mut c: u32 = SwissNameDictionary::kInitialCapacity;
        while c <= SwissNameDictionary::kGroupWidth {
            if SwissNameDictionary::MaxUsableCapacity(c) == c {
                vector_u32::__Cr_push_back_u32_ref_333f9(&raw mut capacities_allowing_full_utilization, &raw const c);
            }
            c = c.wrapping_mul(2);
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_37e97(
                t_1.p(),
                SharedSwissTableTests_RuntimeTestRunner_TestAtFullCapacity_Lambda { _empty: 0 },
            );
            TestSequence_RuntimeTestRunner::WithInitialCapacities(
                isolate,
                &raw const capacities_allowing_full_utilization,
                t_1.live(),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestAtFullCapacity_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestAtFullCapacity_Lambda {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestAtFullCapacity_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            SharedSwissTableTests_CSATestRunner::AddMultiple(
                s,
                (*s).initial_capacity,
                {
                    string::ctor_0(t_1.p(), c"k_full_capacity".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                {
                    string::ctor_0(t_2.p(), c"v_full_capacity".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                },
                0,
            );
        }
        // No resize must have happened.
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f((*s).initial_capacity),
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f((*s).initial_capacity),
            optional_u32::new_i32_0(0),
        );
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            SharedSwissTableTests_CSATestRunner::CheckMultiple(
                s,
                (*s).initial_capacity,
                {
                    string::ctor_0(t_3.p(), c"k_full_capacity".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                },
                {
                    string::ctor_0(t_4.p(), c"v_full_capacity".as_ptr(), rt::zeroed!(allocator_i8));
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
            string::ctor_0(&raw mut (*v_6).str_, c"non_existing_key".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_6).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(0));
            (*v_6).h2_override = FakeH2Opt::new_FakeH2_0(FakeH2 { value: 1 });
            TestSequence_CSATestRunner::CheckKeyAbsent(s, t_5.live());
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestAtFullCapacity_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            SharedSwissTableTests_RuntimeTestRunner::AddMultiple(
                s,
                (*s).initial_capacity,
                {
                    string::ctor_0(t_1.p(), c"k_full_capacity".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                },
                {
                    string::ctor_0(t_2.p(), c"v_full_capacity".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                },
                0,
            );
        }
        // No resize must have happened.
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f((*s).initial_capacity),
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f((*s).initial_capacity),
            optional_u32::new_i32_0(0),
        );
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            SharedSwissTableTests_RuntimeTestRunner::CheckMultiple(
                s,
                (*s).initial_capacity,
                {
                    string::ctor_0(t_3.p(), c"k_full_capacity".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                },
                {
                    string::ctor_0(t_4.p(), c"v_full_capacity".as_ptr(), rt::zeroed!(allocator_i8));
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
            string::ctor_0(&raw mut (*v_6).str_, c"non_existing_key".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_6).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(0));
            (*v_6).h2_override = FakeH2Opt::new_FakeH2_0(FakeH2 { value: 1 });
            TestSequence_RuntimeTestRunner::CheckKeyAbsent(s, t_5.live());
        }
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestEnumerationOrder(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestEnumerationOrder(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestSameH2(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        let mut i: u32 = 0;
        {
            rt::large_temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_cae7c(
                t_1.p(),
                SharedSwissTableTests_CSATestRunner_TestSameH2_Lambda { i: &raw mut i },
            );
            TestSequence_CSATestRunner::WithAllInterestingInitialCapacities(isolate, t_1.live());
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestSameH2(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        let mut i: u32 = 0;
        {
            rt::large_temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_a94f7(
                t_1.p(),
                SharedSwissTableTests_RuntimeTestRunner_TestSameH2_Lambda { i: &raw mut i },
            );
            TestSequence_RuntimeTestRunner::WithAllInterestingInitialCapacities(isolate, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestSameH2_Lambda {
    pub i: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestSameH2_Lambda {
    pub i: *mut u32,
}

impl SharedSwissTableTests_CSATestRunner_TestSameH2_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        // Let's try a few different values for h1, starting at big_modulus;.
        let first_h1: u32 =
            (*(*this).i).wrapping_mul(13).wrapping_add(SharedSwissTableTests_CSATestRunner::kBigModulus);
        let second_h1: u32 = first_h1.wrapping_add((*s).initial_capacity);
        let first_entry: u32 = rt::rem(first_h1, (*s).initial_capacity);
        let second_entry: u32 = rt::rem(first_h1.wrapping_add(1), (*s).initial_capacity);
        // Add two keys with same H1 modulo capacity and same H2.
        let mut k1 = rt::room!(Key);
        string::ctor_0(&raw mut k1.str_, c"first_key".as_ptr(), rt::zeroed!(allocator_i8));
        k1.h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(first_h1));
        k1.h2_override = FakeH2Opt::new_FakeH2_0(FakeH2 { value: 42 });
        let _k1 = rt::guard(&raw mut k1);
        let mut k2 = rt::room!(Key);
        string::ctor_0(&raw mut k2.str_, c"second_key".as_ptr(), rt::zeroed!(allocator_i8));
        k2.h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(second_h1));
        k2.h2_override = FakeH2Opt::new_FakeH2_0(FakeH2 { value: 42 });
        let _k2 = rt::guard(&raw mut k2);
        {
            rt::temp!(t_1, optional_string);
            optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_e2042(t_1.p(), c"v1".as_ptr() as *const [i8; 3]);
            TestSequence_CSATestRunner::Add(s, &raw const k1, t_1.live(), *kNoDetails.p());
        }
        {
            rt::temp!(t_2, optional_string);
            optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_e2042(t_2.p(), c"v2".as_ptr() as *const [i8; 3]);
            TestSequence_CSATestRunner::Add(s, &raw const k2, t_2.live(), *kNoDetails.p());
        }
        {
            rt::temp!(t_3, optional_string);
            TestSequence_CSATestRunner::CheckDataAtKey(
                s,
                &raw const k1,
                optional_InternalIndex::new_InternalIndex_0(InternalIndex::new(first_entry as usize)),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_e2042(
                        t_3.p(),
                        c"v1".as_ptr() as *const [i8; 3],
                    );
                    t_3.live()
                },
                *kNoDetails.p(),
            );
        }
        {
            rt::temp!(t_4, optional_string);
            TestSequence_CSATestRunner::CheckDataAtKey(
                s,
                &raw const k2,
                optional_InternalIndex::new_InternalIndex_0(InternalIndex::new(second_entry as usize)),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_e2042(
                        t_4.p(),
                        c"v2".as_ptr() as *const [i8; 3],
                    );
                    t_4.live()
                },
                *kNoDetails.p(),
            );
        }
        // Deletion works, too.
        TestSequence_CSATestRunner::DeleteByKey(s, &raw const k2);
        TestSequence_CSATestRunner::CheckHasKey(s, &raw const k1);
        TestSequence_CSATestRunner::CheckKeyAbsent(s, &raw const k2);
        *(*this).i = (*(*this).i).wrapping_add(1);
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestSameH2_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        // Let's try a few different values for h1, starting at big_modulus;.
        let first_h1: u32 =
            (*(*this).i).wrapping_mul(13).wrapping_add(SharedSwissTableTests_RuntimeTestRunner::kBigModulus);
        let second_h1: u32 = first_h1.wrapping_add((*s).initial_capacity);
        let first_entry: u32 = rt::rem(first_h1, (*s).initial_capacity);
        let second_entry: u32 = rt::rem(first_h1.wrapping_add(1), (*s).initial_capacity);
        // Add two keys with same H1 modulo capacity and same H2.
        let mut k1 = rt::room!(Key);
        string::ctor_0(&raw mut k1.str_, c"first_key".as_ptr(), rt::zeroed!(allocator_i8));
        k1.h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(first_h1));
        k1.h2_override = FakeH2Opt::new_FakeH2_0(FakeH2 { value: 42 });
        let _k1 = rt::guard(&raw mut k1);
        let mut k2 = rt::room!(Key);
        string::ctor_0(&raw mut k2.str_, c"second_key".as_ptr(), rt::zeroed!(allocator_i8));
        k2.h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(second_h1));
        k2.h2_override = FakeH2Opt::new_FakeH2_0(FakeH2 { value: 42 });
        let _k2 = rt::guard(&raw mut k2);
        {
            rt::temp!(t_1, optional_string);
            optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_e2042(t_1.p(), c"v1".as_ptr() as *const [i8; 3]);
            TestSequence_RuntimeTestRunner::Add(s, &raw const k1, t_1.live(), *kNoDetails.p());
        }
        {
            rt::temp!(t_2, optional_string);
            optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_e2042(t_2.p(), c"v2".as_ptr() as *const [i8; 3]);
            TestSequence_RuntimeTestRunner::Add(s, &raw const k2, t_2.live(), *kNoDetails.p());
        }
        {
            rt::temp!(t_3, optional_string);
            TestSequence_RuntimeTestRunner::CheckDataAtKey(
                s,
                &raw const k1,
                optional_InternalIndex::new_InternalIndex_0(InternalIndex::new(first_entry as usize)),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_e2042(
                        t_3.p(),
                        c"v1".as_ptr() as *const [i8; 3],
                    );
                    t_3.live()
                },
                *kNoDetails.p(),
            );
        }
        {
            rt::temp!(t_4, optional_string);
            TestSequence_RuntimeTestRunner::CheckDataAtKey(
                s,
                &raw const k2,
                optional_InternalIndex::new_InternalIndex_0(InternalIndex::new(second_entry as usize)),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_e2042(
                        t_4.p(),
                        c"v2".as_ptr() as *const [i8; 3],
                    );
                    t_4.live()
                },
                *kNoDetails.p(),
            );
        }
        // Deletion works, too.
        TestSequence_RuntimeTestRunner::DeleteByKey(s, &raw const k2);
        TestSequence_RuntimeTestRunner::CheckHasKey(s, &raw const k1);
        TestSequence_RuntimeTestRunner::CheckKeyAbsent(s, &raw const k2);
        *(*this).i = (*(*this).i).wrapping_add(1);
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestReAddSameKey(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_f7d7b(
                t_1.p(),
                SharedSwissTableTests_CSATestRunner_TestReAddSameKey_Lambda { _empty: 0 },
            );
            TestSequence_CSATestRunner::WithInitialCapacity(isolate, 4, t_1.live());
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestReAddSameKey(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_1fe3f(
                t_1.p(),
                SharedSwissTableTests_RuntimeTestRunner_TestReAddSameKey_Lambda { _empty: 0 },
            );
            TestSequence_RuntimeTestRunner::WithInitialCapacity(isolate, 4, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestReAddSameKey_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestReAddSameKey_Lambda {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestReAddSameKey_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        {
            rt::temp!(t_1, Key);
            rt::temp!(t_3, optional_string);
            let v_2 = t_1.p();
            string::ctor_0(&raw mut (*v_2).str_, c"some_key".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_2).h1_override = FakeH1Opt::new();
            (*v_2).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::Add(
                s,
                t_1.live(),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_fd2b3(
                        t_3.p(),
                        c"some_value".as_ptr() as *const [i8; 11],
                    );
                    t_3.live()
                },
                optional_PropertyDetails::new_PropertyDetails_0(SharedSwissTableTests_CSATestRunner::distinct_details(
                    0, 0,
                )),
            );
        }
        {
            rt::temp!(t_4, Key);
            let v_5 = t_4.p();
            string::ctor_0(&raw mut (*v_5).str_, c"some_key".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_5).h1_override = FakeH1Opt::new();
            (*v_5).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::DeleteByKey(s, t_4.live());
        }
        {
            rt::temp!(t_6, Key);
            rt::temp!(t_8, optional_string);
            let v_7 = t_6.p();
            string::ctor_0(&raw mut (*v_7).str_, c"some_key".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_7).h1_override = FakeH1Opt::new();
            (*v_7).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::Add(
                s,
                t_6.live(),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_b308f(
                        t_8.p(),
                        c"new_value".as_ptr() as *const [i8; 10],
                    );
                    t_8.live()
                },
                optional_PropertyDetails::new_PropertyDetails_0(SharedSwissTableTests_CSATestRunner::distinct_details(
                    1, 0,
                )),
            );
        }
        {
            rt::temp!(t_9, Key);
            rt::temp!(t_11, optional_string);
            let v_10 = t_9.p();
            string::ctor_0(&raw mut (*v_10).str_, c"some_key".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_10).h1_override = FakeH1Opt::new();
            (*v_10).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::CheckDataAtKey(
                s,
                t_9.live(),
                *kIndexUnknown.p(),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_b308f(
                        t_11.p(),
                        c"new_value".as_ptr() as *const [i8; 10],
                    );
                    t_11.live()
                },
                optional_PropertyDetails::new_PropertyDetails_0(SharedSwissTableTests_CSATestRunner::distinct_details(
                    1, 0,
                )),
            );
        }
        {
            rt::temp!(t_13, [string; 1]);
            rt::temp!(t_12, vector_string);
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                t_12.p(),
                initializer_list_string {
                    __begin_: {
                        let a_14 = t_13.p() as *mut string;
                        string::ctor_0(a_14, c"some_key".as_ptr(), rt::zeroed!(allocator_i8));
                        t_13.live()
                    } as *const string,
                    __size_: 1,
                },
            );
            TestSequence_CSATestRunner::CheckEnumerationOrder(s, t_12.live());
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestReAddSameKey_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        {
            rt::temp!(t_1, Key);
            rt::temp!(t_3, optional_string);
            let v_2 = t_1.p();
            string::ctor_0(&raw mut (*v_2).str_, c"some_key".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_2).h1_override = FakeH1Opt::new();
            (*v_2).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::Add(
                s,
                t_1.live(),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_fd2b3(
                        t_3.p(),
                        c"some_value".as_ptr() as *const [i8; 11],
                    );
                    t_3.live()
                },
                optional_PropertyDetails::new_PropertyDetails_0(
                    SharedSwissTableTests_RuntimeTestRunner::distinct_details(0, 0),
                ),
            );
        }
        {
            rt::temp!(t_4, Key);
            let v_5 = t_4.p();
            string::ctor_0(&raw mut (*v_5).str_, c"some_key".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_5).h1_override = FakeH1Opt::new();
            (*v_5).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::DeleteByKey(s, t_4.live());
        }
        {
            rt::temp!(t_6, Key);
            rt::temp!(t_8, optional_string);
            let v_7 = t_6.p();
            string::ctor_0(&raw mut (*v_7).str_, c"some_key".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_7).h1_override = FakeH1Opt::new();
            (*v_7).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::Add(
                s,
                t_6.live(),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_b308f(
                        t_8.p(),
                        c"new_value".as_ptr() as *const [i8; 10],
                    );
                    t_8.live()
                },
                optional_PropertyDetails::new_PropertyDetails_0(
                    SharedSwissTableTests_RuntimeTestRunner::distinct_details(1, 0),
                ),
            );
        }
        {
            rt::temp!(t_9, Key);
            rt::temp!(t_11, optional_string);
            let v_10 = t_9.p();
            string::ctor_0(&raw mut (*v_10).str_, c"some_key".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_10).h1_override = FakeH1Opt::new();
            (*v_10).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::CheckDataAtKey(
                s,
                t_9.live(),
                *kIndexUnknown.p(),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_b308f(
                        t_11.p(),
                        c"new_value".as_ptr() as *const [i8; 10],
                    );
                    t_11.live()
                },
                optional_PropertyDetails::new_PropertyDetails_0(
                    SharedSwissTableTests_RuntimeTestRunner::distinct_details(1, 0),
                ),
            );
        }
        {
            rt::temp!(t_13, [string; 1]);
            rt::temp!(t_12, vector_string);
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                t_12.p(),
                initializer_list_string {
                    __begin_: {
                        let a_14 = t_13.p() as *mut string;
                        string::ctor_0(a_14, c"some_key".as_ptr(), rt::zeroed!(allocator_i8));
                        t_13.live()
                    } as *const string,
                    __size_: 1,
                },
            );
            TestSequence_RuntimeTestRunner::CheckEnumerationOrder(s, t_12.live());
        }
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestBeyondInitialGroup(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_0874b(
                t_1.p(),
                SharedSwissTableTests_CSATestRunner_TestBeyondInitialGroup_Lambda { _empty: 0 },
            );
            TestSequence_CSATestRunner::WithInitialCapacity(isolate, 128, t_1.live());
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestBeyondInitialGroup(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_ed7e0(
                t_1.p(),
                SharedSwissTableTests_RuntimeTestRunner_TestBeyondInitialGroup_Lambda { _empty: 0 },
            );
            TestSequence_RuntimeTestRunner::WithInitialCapacity(isolate, 128, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestBeyondInitialGroup_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestBeyondInitialGroup_Lambda {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestBeyondInitialGroup_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        let h1: u32 = 33;
        let count: u32 = 37;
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
                rt::temp!(t_5, optional_string);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
                (*v_4).h2_override = FakeH2Opt::new();
                TestSequence_CSATestRunner::Add(
                    s,
                    t_3.live(),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_5.p(), &raw mut value);
                        t_5.live()
                    },
                    *kNoDetails.p(),
                );
            }
        }
        {
            rt::temp!(t_6, Key);
            rt::temp!(t_8, optional_string);
            let v_7 = t_6.p();
            string::ctor_0(&raw mut (*v_7).str_, c"key36".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_7).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
            (*v_7).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::CheckDataAtKey(
                s,
                t_6.live(),
                *kIndexUnknown.p(),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_8ad63(
                        t_8.p(),
                        c"value36".as_ptr() as *const [i8; 8],
                    );
                    t_8.live()
                },
                *kNoDetails.p(),
            );
        }
        // Deleting something shouldn't disturb further additions.
        {
            rt::temp!(t_9, Key);
            let v_10 = t_9.p();
            string::ctor_0(&raw mut (*v_10).str_, c"key14".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_10).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
            (*v_10).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::DeleteByKey(s, t_9.live());
        }
        {
            rt::temp!(t_11, Key);
            let v_12 = t_11.p();
            string::ctor_0(&raw mut (*v_12).str_, c"key15".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_12).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
            (*v_12).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::DeleteByKey(s, t_11.live());
        }
        {
            rt::temp!(t_13, Key);
            let v_14 = t_13.p();
            string::ctor_0(&raw mut (*v_14).str_, c"key16".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_14).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
            (*v_14).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::DeleteByKey(s, t_13.live());
        }
        {
            rt::temp!(t_15, Key);
            let v_16 = t_15.p();
            string::ctor_0(&raw mut (*v_16).str_, c"key17".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_16).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
            (*v_16).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::DeleteByKey(s, t_15.live());
        }
        {
            rt::temp!(t_17, Key);
            rt::temp!(t_19, optional_string);
            let v_18 = t_17.p();
            string::ctor_0(&raw mut (*v_18).str_, c"key37".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_18).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
            (*v_18).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::Add(
                s,
                t_17.live(),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_8ad63(
                        t_19.p(),
                        c"value37".as_ptr() as *const [i8; 8],
                    );
                    t_19.live()
                },
                *kNoDetails.p(),
            );
        }
        {
            rt::temp!(t_20, Key);
            rt::temp!(t_22, optional_string);
            let v_21 = t_20.p();
            string::ctor_0(&raw mut (*v_21).str_, c"key37".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_21).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
            (*v_21).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::CheckDataAtKey(
                s,
                t_20.live(),
                *kIndexUnknown.p(),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_8ad63(
                        t_22.p(),
                        c"value37".as_ptr() as *const [i8; 8],
                    );
                    t_22.live()
                },
                *kNoDetails.p(),
            );
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestBeyondInitialGroup_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        let h1: u32 = 33;
        let count: u32 = 37;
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
                rt::temp!(t_5, optional_string);
                let v_4 = t_3.p();
                string::__Cr_ctor_string_ref_366d5(&raw mut (*v_4).str_, &raw const key);
                (*v_4).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
                (*v_4).h2_override = FakeH2Opt::new();
                TestSequence_RuntimeTestRunner::Add(
                    s,
                    t_3.live(),
                    {
                        optional_string::__Cr_ctor_string_ref_0_string_ref_389_5c2e4(t_5.p(), &raw mut value);
                        t_5.live()
                    },
                    *kNoDetails.p(),
                );
            }
        }
        {
            rt::temp!(t_6, Key);
            rt::temp!(t_8, optional_string);
            let v_7 = t_6.p();
            string::ctor_0(&raw mut (*v_7).str_, c"key36".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_7).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
            (*v_7).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::CheckDataAtKey(
                s,
                t_6.live(),
                *kIndexUnknown.p(),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_8ad63(
                        t_8.p(),
                        c"value36".as_ptr() as *const [i8; 8],
                    );
                    t_8.live()
                },
                *kNoDetails.p(),
            );
        }
        // Deleting something shouldn't disturb further additions.
        {
            rt::temp!(t_9, Key);
            let v_10 = t_9.p();
            string::ctor_0(&raw mut (*v_10).str_, c"key14".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_10).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
            (*v_10).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::DeleteByKey(s, t_9.live());
        }
        {
            rt::temp!(t_11, Key);
            let v_12 = t_11.p();
            string::ctor_0(&raw mut (*v_12).str_, c"key15".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_12).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
            (*v_12).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::DeleteByKey(s, t_11.live());
        }
        {
            rt::temp!(t_13, Key);
            let v_14 = t_13.p();
            string::ctor_0(&raw mut (*v_14).str_, c"key16".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_14).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
            (*v_14).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::DeleteByKey(s, t_13.live());
        }
        {
            rt::temp!(t_15, Key);
            let v_16 = t_15.p();
            string::ctor_0(&raw mut (*v_16).str_, c"key17".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_16).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
            (*v_16).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::DeleteByKey(s, t_15.live());
        }
        {
            rt::temp!(t_17, Key);
            rt::temp!(t_19, optional_string);
            let v_18 = t_17.p();
            string::ctor_0(&raw mut (*v_18).str_, c"key37".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_18).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
            (*v_18).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::Add(
                s,
                t_17.live(),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_8ad63(
                        t_19.p(),
                        c"value37".as_ptr() as *const [i8; 8],
                    );
                    t_19.live()
                },
                *kNoDetails.p(),
            );
        }
        {
            rt::temp!(t_20, Key);
            rt::temp!(t_22, optional_string);
            let v_21 = t_20.p();
            string::ctor_0(&raw mut (*v_21).str_, c"key37".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_21).h1_override = FakeH1Opt::new_FakeH1_0(FakeH1::new(h1));
            (*v_21).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::CheckDataAtKey(
                s,
                t_20.live(),
                *kIndexUnknown.p(),
                {
                    optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_8ad63(
                        t_22.p(),
                        c"value37".as_ptr() as *const [i8; 8],
                    );
                    t_22.live()
                },
                *kNoDetails.p(),
            );
        }
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestWrapAround(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestWrapAround(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestRehashInplace(isolate: *mut Isolate) {
        // This test may fully fill the table and hardly depends on the underlying
        // shape (e.g., meta table structure). Thus not testing overly large
        // capacities.
        let mut capacities_to_test = rt::room!(vector_u32);
        vector_u32::ctor_initializer_list_u32(
            &raw mut capacities_to_test,
            initializer_list_u32 { __begin_: &[4u32, 8, 16, 128, 1024] as *const [u32; 5] as *const u32, __size_: 5 },
        );
        let _capacities_to_test = rt::guard(&raw mut capacities_to_test);
        if TestSequence_CSATestRunner::IsRuntimeTest() {
            {
                rt::large_temp!(t_1, __Cr_function_fn_e37d6);
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_b3db6(
                    t_1.p(),
                    SharedSwissTableTests_CSATestRunner_TestRehashInplace_Lambda { _empty: 0 },
                );
                TestSequence_CSATestRunner::WithInitialCapacities(isolate, &raw const capacities_to_test, t_1.live());
            }
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestRehashInplace(isolate: *mut Isolate) {
        // This test may fully fill the table and hardly depends on the underlying
        // shape (e.g., meta table structure). Thus not testing overly large
        // capacities.
        let mut capacities_to_test = rt::room!(vector_u32);
        vector_u32::ctor_initializer_list_u32(
            &raw mut capacities_to_test,
            initializer_list_u32 { __begin_: &[4u32, 8, 16, 128, 1024] as *const [u32; 5] as *const u32, __size_: 5 },
        );
        let _capacities_to_test = rt::guard(&raw mut capacities_to_test);
        if TestSequence_RuntimeTestRunner::IsRuntimeTest() {
            {
                rt::large_temp!(t_1, __Cr_function_fn_b5f4b);
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_8919f(
                    t_1.p(),
                    SharedSwissTableTests_RuntimeTestRunner_TestRehashInplace_Lambda { _empty: 0 },
                );
                TestSequence_RuntimeTestRunner::WithInitialCapacities(
                    isolate,
                    &raw const capacities_to_test,
                    t_1.live(),
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestRehashInplace_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestRehashInplace_Lambda {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestRehashInplace_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        if (*s).initial_capacity <= 8 {
            {
                rt::temp!(t_1, string);
                rt::temp!(t_2, string);
                string::ctor_0(t_1.p(), c"key".as_ptr(), rt::zeroed!(allocator_i8));
                SharedSwissTableTests_CSATestRunner::AddMultiple(
                    s,
                    3,
                    t_1.live(),
                    {
                        string::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator_i8));
                        t_2.live()
                    },
                    0,
                );
            }
            {
                rt::temp!(t_3, Key);
                let v_4 = t_3.p();
                string::ctor_0(&raw mut (*v_4).str_, c"key0".as_ptr(), rt::zeroed!(allocator_i8));
                (*v_4).h1_override = FakeH1Opt::new();
                (*v_4).h2_override = FakeH2Opt::new();
                TestSequence_CSATestRunner::DeleteByKey(s, t_3.live());
            }
            // We shouldn't have done a resize on deletion or addition:
            TestSequence_CSATestRunner::CheckCounts(
                s,
                optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f((*s).initial_capacity),
                optional_u32::new_i32_0(2),
                optional_u32::new_i32_0(1),
            );
            TestSequence_CSATestRunner::RehashInplace(s);
            {
                rt::temp!(t_5, Key);
                rt::temp!(t_7, optional_string);
                let v_6 = t_5.p();
                string::ctor_0(&raw mut (*v_6).str_, c"key1".as_ptr(), rt::zeroed!(allocator_i8));
                (*v_6).h1_override = FakeH1Opt::new();
                (*v_6).h2_override = FakeH2Opt::new();
                TestSequence_CSATestRunner::CheckDataAtKey(
                    s,
                    t_5.live(),
                    *kIndexUnknown.p(),
                    {
                        optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_71d89(
                            t_7.p(),
                            c"value1".as_ptr() as *const [i8; 7],
                        );
                        t_7.live()
                    },
                    *kNoDetails.p(),
                );
            }
            {
                rt::temp!(t_8, Key);
                rt::temp!(t_10, optional_string);
                let v_9 = t_8.p();
                string::ctor_0(&raw mut (*v_9).str_, c"key2".as_ptr(), rt::zeroed!(allocator_i8));
                (*v_9).h1_override = FakeH1Opt::new();
                (*v_9).h2_override = FakeH2Opt::new();
                TestSequence_CSATestRunner::CheckDataAtKey(
                    s,
                    t_8.live(),
                    *kIndexUnknown.p(),
                    {
                        optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_71d89(
                            t_10.p(),
                            c"value2".as_ptr() as *const [i8; 7],
                        );
                        t_10.live()
                    },
                    *kNoDetails.p(),
                );
            }
            {
                rt::temp!(t_12, [string; 2]);
                rt::temp!(t_11, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_11.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_13 = t_12.p() as *mut string;
                            string::ctor_0(a_13, c"key1".as_ptr(), rt::zeroed!(allocator_i8));
                            string::ctor_0(a_13.add(1), c"key2".as_ptr(), rt::zeroed!(allocator_i8));
                            t_12.live()
                        } as *const string,
                        __size_: 2,
                    },
                );
                TestSequence_CSATestRunner::CheckEnumerationOrder(s, t_11.live());
            }
        } else {
            let count: u32 = SwissNameDictionary::MaxUsableCapacity((*s).initial_capacity).wrapping_sub(5);
            {
                rt::temp!(t_14, string);
                rt::temp!(t_15, string);
                string::ctor_0(t_14.p(), c"key".as_ptr(), rt::zeroed!(allocator_i8));
                SharedSwissTableTests_CSATestRunner::AddMultiple(
                    s,
                    count,
                    t_14.live(),
                    {
                        string::ctor_0(t_15.p(), c"value".as_ptr(), rt::zeroed!(allocator_i8));
                        t_15.live()
                    },
                    0,
                );
            }
            {
                rt::temp!(t_16, Key);
                let v_17 = t_16.p();
                string::ctor_0(&raw mut (*v_17).str_, c"key1".as_ptr(), rt::zeroed!(allocator_i8));
                (*v_17).h1_override = FakeH1Opt::new();
                (*v_17).h2_override = FakeH2Opt::new();
                TestSequence_CSATestRunner::DeleteByKey(s, t_16.live());
            }
            {
                rt::temp!(t_18, Key);
                let v_19 = t_18.p();
                string::ctor_0(&raw mut (*v_19).str_, c"key2".as_ptr(), rt::zeroed!(allocator_i8));
                (*v_19).h1_override = FakeH1Opt::new();
                (*v_19).h2_override = FakeH2Opt::new();
                TestSequence_CSATestRunner::DeleteByKey(s, t_18.live());
            }
            {
                rt::temp!(t_22, string);
                rt::temp!(t_20, Key);
                let v_21 = t_20.p();
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut (*v_21).str_, c"key".as_ptr(), {
                    to_string_u32(t_22.p(), count.wrapping_sub(1));
                    t_22.live()
                });
                (*v_21).h1_override = FakeH1Opt::new();
                (*v_21).h2_override = FakeH2Opt::new();
                TestSequence_CSATestRunner::DeleteByKey(s, t_20.live());
            }
            // We shouldn't have done a resize on deletion or addition:
            TestSequence_CSATestRunner::CheckCounts(
                s,
                optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f((*s).initial_capacity),
                optional_u32::new_u32_0(count.wrapping_sub(3)),
                optional_u32::new_i32_0(3),
            );
            TestSequence_CSATestRunner::RehashInplace(s);
            let mut expected_enum_order = vector_string::__Cr_new_5aa64();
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
                    rt::temp!(t_26, optional_string);
                    let v_25 = t_24.p();
                    string::__Cr_ctor_string_ref_366d5(&raw mut (*v_25).str_, &raw const key);
                    (*v_25).h1_override = FakeH1Opt::new();
                    (*v_25).h2_override = FakeH2Opt::new();
                    TestSequence_CSATestRunner::CheckDataAtKey(
                        s,
                        t_24.live(),
                        *kIndexUnknown.p(),
                        {
                            optional_string::__Cr_ctor_string_0_string_ref_389_4b8f5(t_26.p(), {
                                op_add_i8_char_traits_i8_allocator_i8_3740(t_27.p(), c"value".as_ptr(), {
                                    to_string_u32(t_28.p(), i);
                                    t_28.live()
                                });
                                t_27.live()
                            });
                            t_26.live()
                        },
                        optional_PropertyDetails::new_PropertyDetails_ref_0(d),
                    );
                }
                vector_string::__Cr_push_back_string_ref_ccded(&raw mut expected_enum_order, &raw const key);
            }
            TestSequence_CSATestRunner::CheckEnumerationOrder(s, &raw const expected_enum_order);
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestRehashInplace_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        if (*s).initial_capacity <= 8 {
            {
                rt::temp!(t_1, string);
                rt::temp!(t_2, string);
                string::ctor_0(t_1.p(), c"key".as_ptr(), rt::zeroed!(allocator_i8));
                SharedSwissTableTests_RuntimeTestRunner::AddMultiple(
                    s,
                    3,
                    t_1.live(),
                    {
                        string::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator_i8));
                        t_2.live()
                    },
                    0,
                );
            }
            {
                rt::temp!(t_3, Key);
                let v_4 = t_3.p();
                string::ctor_0(&raw mut (*v_4).str_, c"key0".as_ptr(), rt::zeroed!(allocator_i8));
                (*v_4).h1_override = FakeH1Opt::new();
                (*v_4).h2_override = FakeH2Opt::new();
                TestSequence_RuntimeTestRunner::DeleteByKey(s, t_3.live());
            }
            // We shouldn't have done a resize on deletion or addition:
            TestSequence_RuntimeTestRunner::CheckCounts(
                s,
                optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f((*s).initial_capacity),
                optional_u32::new_i32_0(2),
                optional_u32::new_i32_0(1),
            );
            TestSequence_RuntimeTestRunner::RehashInplace(s);
            {
                rt::temp!(t_5, Key);
                rt::temp!(t_7, optional_string);
                let v_6 = t_5.p();
                string::ctor_0(&raw mut (*v_6).str_, c"key1".as_ptr(), rt::zeroed!(allocator_i8));
                (*v_6).h1_override = FakeH1Opt::new();
                (*v_6).h2_override = FakeH2Opt::new();
                TestSequence_RuntimeTestRunner::CheckDataAtKey(
                    s,
                    t_5.live(),
                    *kIndexUnknown.p(),
                    {
                        optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_71d89(
                            t_7.p(),
                            c"value1".as_ptr() as *const [i8; 7],
                        );
                        t_7.live()
                    },
                    *kNoDetails.p(),
                );
            }
            {
                rt::temp!(t_8, Key);
                rt::temp!(t_10, optional_string);
                let v_9 = t_8.p();
                string::ctor_0(&raw mut (*v_9).str_, c"key2".as_ptr(), rt::zeroed!(allocator_i8));
                (*v_9).h1_override = FakeH1Opt::new();
                (*v_9).h2_override = FakeH2Opt::new();
                TestSequence_RuntimeTestRunner::CheckDataAtKey(
                    s,
                    t_8.live(),
                    *kIndexUnknown.p(),
                    {
                        optional_string::__Cr_ctor_i8_array_ref_0_i8_array_ref_389_71d89(
                            t_10.p(),
                            c"value2".as_ptr() as *const [i8; 7],
                        );
                        t_10.live()
                    },
                    *kNoDetails.p(),
                );
            }
            {
                rt::temp!(t_12, [string; 2]);
                rt::temp!(t_11, vector_string);
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_11.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_13 = t_12.p() as *mut string;
                            string::ctor_0(a_13, c"key1".as_ptr(), rt::zeroed!(allocator_i8));
                            string::ctor_0(a_13.add(1), c"key2".as_ptr(), rt::zeroed!(allocator_i8));
                            t_12.live()
                        } as *const string,
                        __size_: 2,
                    },
                );
                TestSequence_RuntimeTestRunner::CheckEnumerationOrder(s, t_11.live());
            }
        } else {
            let count: u32 = SwissNameDictionary::MaxUsableCapacity((*s).initial_capacity).wrapping_sub(5);
            {
                rt::temp!(t_14, string);
                rt::temp!(t_15, string);
                string::ctor_0(t_14.p(), c"key".as_ptr(), rt::zeroed!(allocator_i8));
                SharedSwissTableTests_RuntimeTestRunner::AddMultiple(
                    s,
                    count,
                    t_14.live(),
                    {
                        string::ctor_0(t_15.p(), c"value".as_ptr(), rt::zeroed!(allocator_i8));
                        t_15.live()
                    },
                    0,
                );
            }
            {
                rt::temp!(t_16, Key);
                let v_17 = t_16.p();
                string::ctor_0(&raw mut (*v_17).str_, c"key1".as_ptr(), rt::zeroed!(allocator_i8));
                (*v_17).h1_override = FakeH1Opt::new();
                (*v_17).h2_override = FakeH2Opt::new();
                TestSequence_RuntimeTestRunner::DeleteByKey(s, t_16.live());
            }
            {
                rt::temp!(t_18, Key);
                let v_19 = t_18.p();
                string::ctor_0(&raw mut (*v_19).str_, c"key2".as_ptr(), rt::zeroed!(allocator_i8));
                (*v_19).h1_override = FakeH1Opt::new();
                (*v_19).h2_override = FakeH2Opt::new();
                TestSequence_RuntimeTestRunner::DeleteByKey(s, t_18.live());
            }
            {
                rt::temp!(t_22, string);
                rt::temp!(t_20, Key);
                let v_21 = t_20.p();
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut (*v_21).str_, c"key".as_ptr(), {
                    to_string_u32(t_22.p(), count.wrapping_sub(1));
                    t_22.live()
                });
                (*v_21).h1_override = FakeH1Opt::new();
                (*v_21).h2_override = FakeH2Opt::new();
                TestSequence_RuntimeTestRunner::DeleteByKey(s, t_20.live());
            }
            // We shouldn't have done a resize on deletion or addition:
            TestSequence_RuntimeTestRunner::CheckCounts(
                s,
                optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f((*s).initial_capacity),
                optional_u32::new_u32_0(count.wrapping_sub(3)),
                optional_u32::new_i32_0(3),
            );
            TestSequence_RuntimeTestRunner::RehashInplace(s);
            let mut expected_enum_order = vector_string::__Cr_new_5aa64();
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
                    rt::temp!(t_26, optional_string);
                    let v_25 = t_24.p();
                    string::__Cr_ctor_string_ref_366d5(&raw mut (*v_25).str_, &raw const key);
                    (*v_25).h1_override = FakeH1Opt::new();
                    (*v_25).h2_override = FakeH2Opt::new();
                    TestSequence_RuntimeTestRunner::CheckDataAtKey(
                        s,
                        t_24.live(),
                        *kIndexUnknown.p(),
                        {
                            optional_string::__Cr_ctor_string_0_string_ref_389_4b8f5(t_26.p(), {
                                op_add_i8_char_traits_i8_allocator_i8_3740(t_27.p(), c"value".as_ptr(), {
                                    to_string_u32(t_28.p(), i);
                                    t_28.live()
                                });
                                t_27.live()
                            });
                            t_26.live()
                        },
                        optional_PropertyDetails::new_PropertyDetails_ref_0(d),
                    );
                }
                vector_string::__Cr_push_back_string_ref_ccded(&raw mut expected_enum_order, &raw const key);
            }
            TestSequence_RuntimeTestRunner::CheckEnumerationOrder(s, &raw const expected_enum_order);
        }
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestShrink(isolate: *mut Isolate) {
        if TestSequence_CSATestRunner::IsRuntimeTest() {
            {
                rt::large_temp!(t_1, __Cr_function_fn_e37d6);
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_70eaa(
                    t_1.p(),
                    SharedSwissTableTests_CSATestRunner_TestShrink_Lambda { _empty: 0 },
                );
                TestSequence_CSATestRunner::WithInitialCapacity(isolate, 32, t_1.live());
            }
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestShrink(isolate: *mut Isolate) {
        if TestSequence_RuntimeTestRunner::IsRuntimeTest() {
            {
                rt::large_temp!(t_1, __Cr_function_fn_b5f4b);
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_b1814(
                    t_1.p(),
                    SharedSwissTableTests_RuntimeTestRunner_TestShrink_Lambda { _empty: 0 },
                );
                TestSequence_RuntimeTestRunner::WithInitialCapacity(isolate, 32, t_1.live());
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestShrink_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestShrink_Lambda {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestShrink_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        // Filling less than a forth of the table:
        let count: u32 = 4;
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::ctor_0(t_1.p(), c"key".as_ptr(), rt::zeroed!(allocator_i8));
            SharedSwissTableTests_CSATestRunner::AddMultiple(
                s,
                count,
                t_1.live(),
                {
                    string::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                },
                0,
            );
        }
        TestSequence_CSATestRunner::Shrink(s);
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            string::ctor_0(t_3.p(), c"key".as_ptr(), rt::zeroed!(allocator_i8));
            SharedSwissTableTests_CSATestRunner::CheckMultiple(
                s,
                count,
                t_3.live(),
                {
                    string::ctor_0(t_4.p(), c"value".as_ptr(), rt::zeroed!(allocator_i8));
                    t_4.live()
                },
                0,
            );
        }
        // Shrink doesn't shrink to fit, but only halves the capacity.
        let expected_capacity: u32 = (*s).initial_capacity / 2;
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(expected_capacity),
            optional_u32::new_i32_0(4),
            optional_u32::new_i32_0(0),
        );
        {
            rt::temp!(t_6, [string; 4]);
            rt::temp!(t_5, vector_string);
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                t_5.p(),
                initializer_list_string {
                    __begin_: {
                        let a_7 = t_6.p() as *mut string;
                        string::ctor_0(a_7, c"key0".as_ptr(), rt::zeroed!(allocator_i8));
                        string::ctor_0(a_7.add(1), c"key1".as_ptr(), rt::zeroed!(allocator_i8));
                        string::ctor_0(a_7.add(2), c"key2".as_ptr(), rt::zeroed!(allocator_i8));
                        string::ctor_0(a_7.add(3), c"key3".as_ptr(), rt::zeroed!(allocator_i8));
                        t_6.live()
                    } as *const string,
                    __size_: 4,
                },
            );
            TestSequence_CSATestRunner::CheckEnumerationOrder(s, t_5.live());
        }
        TestSequence_CSATestRunner::VerifyHeap(s);
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestShrink_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        // Filling less than a forth of the table:
        let count: u32 = 4;
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::ctor_0(t_1.p(), c"key".as_ptr(), rt::zeroed!(allocator_i8));
            SharedSwissTableTests_RuntimeTestRunner::AddMultiple(
                s,
                count,
                t_1.live(),
                {
                    string::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                },
                0,
            );
        }
        TestSequence_RuntimeTestRunner::Shrink(s);
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            string::ctor_0(t_3.p(), c"key".as_ptr(), rt::zeroed!(allocator_i8));
            SharedSwissTableTests_RuntimeTestRunner::CheckMultiple(
                s,
                count,
                t_3.live(),
                {
                    string::ctor_0(t_4.p(), c"value".as_ptr(), rt::zeroed!(allocator_i8));
                    t_4.live()
                },
                0,
            );
        }
        // Shrink doesn't shrink to fit, but only halves the capacity.
        let expected_capacity: u32 = (*s).initial_capacity / 2;
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_9ce98(expected_capacity),
            optional_u32::new_i32_0(4),
            optional_u32::new_i32_0(0),
        );
        {
            rt::temp!(t_6, [string; 4]);
            rt::temp!(t_5, vector_string);
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                t_5.p(),
                initializer_list_string {
                    __begin_: {
                        let a_7 = t_6.p() as *mut string;
                        string::ctor_0(a_7, c"key0".as_ptr(), rt::zeroed!(allocator_i8));
                        string::ctor_0(a_7.add(1), c"key1".as_ptr(), rt::zeroed!(allocator_i8));
                        string::ctor_0(a_7.add(2), c"key2".as_ptr(), rt::zeroed!(allocator_i8));
                        string::ctor_0(a_7.add(3), c"key3".as_ptr(), rt::zeroed!(allocator_i8));
                        t_6.live()
                    } as *const string,
                    __size_: 4,
                },
            );
            TestSequence_RuntimeTestRunner::CheckEnumerationOrder(s, t_5.live());
        }
        TestSequence_RuntimeTestRunner::VerifyHeap(s);
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestShrinkToInitial(isolate: *mut Isolate) {
        // When shrinking, we never go below SwissNameDictionary::kInitialCapacity.
        if TestSequence_CSATestRunner::IsRuntimeTest() {
            {
                rt::large_temp!(t_1, __Cr_function_fn_e37d6);
                __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_02c0b(
                    t_1.p(),
                    SharedSwissTableTests_CSATestRunner_TestShrinkToInitial_Lambda { _empty: 0 },
                );
                TestSequence_CSATestRunner::WithInitialCapacity(isolate, 8, t_1.live());
            }
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestShrinkToInitial(isolate: *mut Isolate) {
        // When shrinking, we never go below SwissNameDictionary::kInitialCapacity.
        if TestSequence_RuntimeTestRunner::IsRuntimeTest() {
            {
                rt::large_temp!(t_1, __Cr_function_fn_b5f4b);
                __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_335c7(
                    t_1.p(),
                    SharedSwissTableTests_RuntimeTestRunner_TestShrinkToInitial_Lambda { _empty: 0 },
                );
                TestSequence_RuntimeTestRunner::WithInitialCapacity(isolate, 8, t_1.live());
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestShrinkToInitial_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestShrinkToInitial_Lambda {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestShrinkToInitial_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        TestSequence_CSATestRunner::Shrink(s);
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f(SwissNameDictionary::kInitialCapacity),
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
        );
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestShrinkToInitial_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        TestSequence_RuntimeTestRunner::Shrink(s);
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::__Cr_new_u32_ref_0_u32_ref_389_e936f(SwissNameDictionary::kInitialCapacity),
            optional_u32::new_i32_0(0),
            optional_u32::new_i32_0(0),
        );
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestShrinkOnDelete(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !CSATestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_e37d6);
            __Cr_function_fn_e37d6::__Cr_ctor_Lambda_void_Lambda_647_89235(
                t_1.p(),
                SharedSwissTableTests_CSATestRunner_TestShrinkOnDelete_Lambda { _empty: 0 },
            );
            TestSequence_CSATestRunner::WithInitialCapacity(isolate, 32, t_1.live());
        }
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestShrinkOnDelete(isolate: *mut Isolate) {
        // TODO(v8:11330): Remove once CSA implementation has a fallback for
        // non-SSSE3/AVX configurations.
        if !RuntimeTestRunner::IsEnabled() {
            return;
        }
        {
            rt::large_temp!(t_1, __Cr_function_fn_b5f4b);
            __Cr_function_fn_b5f4b::__Cr_ctor_Lambda_void_Lambda_647_97bc3(
                t_1.p(),
                SharedSwissTableTests_RuntimeTestRunner_TestShrinkOnDelete_Lambda { _empty: 0 },
            );
            TestSequence_RuntimeTestRunner::WithInitialCapacity(isolate, 32, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_RuntimeTestRunner_TestShrinkOnDelete_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSwissTableTests_CSATestRunner_TestShrinkOnDelete_Lambda {
    pub _empty: u8,
}

impl SharedSwissTableTests_CSATestRunner_TestShrinkOnDelete_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_CSATestRunner) {
        // Adds key0 ... key9:
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::ctor_0(t_1.p(), c"key".as_ptr(), rt::zeroed!(allocator_i8));
            SharedSwissTableTests_CSATestRunner::AddMultiple(
                s,
                10,
                t_1.live(),
                {
                    string::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                },
                0,
            );
        }
        {
            rt::temp!(t_3, Key);
            let v_4 = t_3.p();
            string::ctor_0(&raw mut (*v_4).str_, c"key9".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_4).h1_override = FakeH1Opt::new();
            (*v_4).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::DeleteByKey(s, t_3.live());
        }
        {
            rt::temp!(t_5, Key);
            let v_6 = t_5.p();
            string::ctor_0(&raw mut (*v_6).str_, c"key8".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_6).h1_override = FakeH1Opt::new();
            (*v_6).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::DeleteByKey(s, t_5.live());
        }
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(32),
            optional_u32::new_i32_0(8),
            optional_u32::new_i32_0(2),
        );
        {
            rt::temp!(t_7, Key);
            let v_8 = t_7.p();
            string::ctor_0(&raw mut (*v_8).str_, c"key7".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_8).h1_override = FakeH1Opt::new();
            (*v_8).h2_override = FakeH2Opt::new();
            TestSequence_CSATestRunner::DeleteByKey(s, t_7.live());
        }
        // Deleted count is 0 after rehash.
        TestSequence_CSATestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(16),
            optional_u32::new_i32_0(7),
            optional_u32::new_i32_0(0),
        );
    }
}

impl SharedSwissTableTests_RuntimeTestRunner_TestShrinkOnDelete_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut TestSequence_RuntimeTestRunner) {
        // Adds key0 ... key9:
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            string::ctor_0(t_1.p(), c"key".as_ptr(), rt::zeroed!(allocator_i8));
            SharedSwissTableTests_RuntimeTestRunner::AddMultiple(
                s,
                10,
                t_1.live(),
                {
                    string::ctor_0(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                },
                0,
            );
        }
        {
            rt::temp!(t_3, Key);
            let v_4 = t_3.p();
            string::ctor_0(&raw mut (*v_4).str_, c"key9".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_4).h1_override = FakeH1Opt::new();
            (*v_4).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::DeleteByKey(s, t_3.live());
        }
        {
            rt::temp!(t_5, Key);
            let v_6 = t_5.p();
            string::ctor_0(&raw mut (*v_6).str_, c"key8".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_6).h1_override = FakeH1Opt::new();
            (*v_6).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::DeleteByKey(s, t_5.live());
        }
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(32),
            optional_u32::new_i32_0(8),
            optional_u32::new_i32_0(2),
        );
        {
            rt::temp!(t_7, Key);
            let v_8 = t_7.p();
            string::ctor_0(&raw mut (*v_8).str_, c"key7".as_ptr(), rt::zeroed!(allocator_i8));
            (*v_8).h1_override = FakeH1Opt::new();
            (*v_8).h2_override = FakeH2Opt::new();
            TestSequence_RuntimeTestRunner::DeleteByKey(s, t_7.live());
        }
        // Deleted count is 0 after rehash.
        TestSequence_RuntimeTestRunner::CheckCounts(
            s,
            optional_u32::new_i32_0(16),
            optional_u32::new_i32_0(7),
            optional_u32::new_i32_0(0),
        );
    }
}

impl SharedSwissTableTests_CSATestRunner {
    #[inline]
    pub unsafe fn TestCopy(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }
}

impl SharedSwissTableTests_RuntimeTestRunner {
    #[inline]
    pub unsafe fn TestCopy(isolate: *mut Isolate) {
        // TODO(v8:11330) Disabling this for now until the real CSA testing has
        // landed.
    }
}
