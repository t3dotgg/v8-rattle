// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-name-dictionary-infra.cc, test/unittests/objects/swiss-name-dictionary-infra.h

use crate::lib::__optional::optional::optional_string;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::allocation_type;
use crate::src::copies::base::logging::{CmpEQImpl_0611, CmpEQImpl_i32_u32, CmpLTImpl_u8_i32, CmpNEImpl_u32_i32};
use crate::src::copies::lib::__optional::optional::optional_u32;
use crate::src::copies::lib::__vector::vector::vector_u32;
use crate::src::copies::lib::initializer_list::{initializer_list_bool, initializer_list_u32};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_Name, DirectHandle_Object, DirectHandle_String_, HandleScope, Handle_Symbol,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::name::{Name, Symbol, name_hash_field_type};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, NONE, PropertyAttributesFromInt, PropertyConstness, PropertyDetails, PropertyKind,
    READ_ONLY, property_cell_type, property_constness, property_kind,
};
use crate::src::objects::swiss_hash_table_helpers::{H2, kH2Bits};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::Tagged_Union_String__Undefined;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref;
use crate::test_::unittests::copies::lib::__functional::function::{__Cr_function_fn_b5f4b, __Cr_function_fn_e37d6};
use crate::test_::unittests::copies::lib::__optional::optional::{
    FakeH1Opt, FakeH2Opt, optional_Handle_Object, optional_InternalIndex, optional_PropertyDetails,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_PropertyDetails;
use crate::test_::unittests::copies::lib::initializer_list::{
    initializer_list_PropertyConstness, initializer_list_PropertyKind,
};
use crate::test_::unittests::copies::lib::unordered_map::{KeyCache, op_eq};
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_FakeH1Opt_ref_FakeH1Opt_ref, CmpEQImpl_FakeH2Opt_ref_FakeH2Opt_ref, CmpEQImpl_Tagged_Name_ref_c7ae,
};
use crate::test_::unittests::objects::swiss_name_dictionary_csa_unittest::CSATestRunner;
use crate::test_::unittests::objects::swiss_name_dictionary_unittest::RuntimeTestRunner;

pub unsafe fn MakeDistinctDetails(ret: *mut vector_PropertyDetails) {
    vector_PropertyDetails::ctor(ret, 32, &PropertyDetails::Empty(property_cell_type::kNoCell));
    let _result = rt::guard(ret);
    let mut i: i32 = 0;
    {
        let mut t_1 = rt::room!([PropertyKind; 2]);
        *(&raw mut t_1 as *mut PropertyKind) = property_kind::kAccessor;
        *(&raw mut t_1 as *mut PropertyKind).add(1) = property_kind::kAccessor;
        let range_1 = initializer_list_PropertyKind { __begin_: &raw mut t_1 as *const PropertyKind, __size_: 2 };
        for kind in rt::values(range_1.begin(), range_1.end()) {
            {
                let mut t_2 = rt::room!([PropertyConstness; 2]);
                *(&raw mut t_2 as *mut PropertyConstness) = property_constness::kConst;
                *(&raw mut t_2 as *mut PropertyConstness).add(1) = property_constness::kMutable;
                let range_2 = initializer_list_PropertyConstness {
                    __begin_: &raw mut t_2 as *const PropertyConstness,
                    __size_: 2,
                };
                for constness in rt::values(range_2.begin(), range_2.end()) {
                    {
                        let mut t_3 = rt::room!([bool; 2]);
                        *(&raw mut t_3 as *mut bool) = true;
                        *(&raw mut t_3 as *mut bool).add(1) = false;
                        let range_3 = initializer_list_bool { __begin_: &raw mut t_3 as *const bool, __size_: 2 };
                        for writeable in rt::values(range_3.begin(), range_3.end()) {
                            {
                                let mut t_4 = rt::room!([bool; 2]);
                                *(&raw mut t_4 as *mut bool) = true;
                                *(&raw mut t_4 as *mut bool).add(1) = false;
                                let range_4 =
                                    initializer_list_bool { __begin_: &raw mut t_4 as *const bool, __size_: 2 };
                                for enumerable in rt::values(range_4.begin(), range_4.end()) {
                                    {
                                        let mut t_5 = rt::room!([bool; 2]);
                                        *(&raw mut t_5 as *mut bool) = true;
                                        *(&raw mut t_5 as *mut bool).add(1) = false;
                                        let range_5 =
                                            initializer_list_bool { __begin_: &raw mut t_5 as *const bool, __size_: 2 };
                                        for configurable in rt::values(range_5.begin(), range_5.end()) {
                                            let mut attrs = NONE as u8;
                                            if !writeable {
                                                attrs |= READ_ONLY as u8;
                                            }
                                            if !enumerable {
                                                attrs |= DONT_ENUM as u8;
                                            }
                                            if !configurable {
                                                attrs |= DONT_DELETE as u8;
                                            }
                                            let attributes = PropertyAttributesFromInt(attrs as i32);
                                            let mut details =
                                                PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
                                                    kind,
                                                    attributes,
                                                    property_cell_type::kNoCell,
                                                    0,
                                                );
                                            details = details.CopyWithConstness(constness);
                                            *vector_PropertyDetails::op_index(ret, i as usize) = details;
                                            i = i.wrapping_add(1);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    _result.forget();
}

// To enable more specific testing, we allow overriding the H1 and H2 hashes for
// a key before adding it to the SwissNameDictionary. The necessary overriding
// of the stored hash happens here. Symbols are compared by identity, we cache
// the Symbol associated with each std::string key. This means that using
// "my_key" twice in the same TestSequence will return the same Symbol
// associated with "my_key" both times. This also means that within a given
// TestSequence, we cannot use the same (std::string) key with different faked
// hashes.
pub unsafe fn CreateKeyWithHash(isolate: *mut Isolate, keys: *mut KeyCache, key: *const Key) -> DirectHandle_Name {
    let mut key_symbol = Handle_Symbol::new();
    let iter = KeyCache::find(keys, &raw const (*key).str_);
    if op_eq(iter, KeyCache::end(keys)) {
        key_symbol = Factory::NewSymbol(Isolate::factory(isolate), allocation_type::kOld);
        // We use the description field to store the original string key for
        // debugging.
        let description = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            string::c_str(&raw const (*key).str_),
            allocation_type::kYoung,
        ));
        Symbol::set_description(
            key_symbol.op_arrow().op_arrow(),
            Tagged_Union_String__Undefined::new_String_(description.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        let new_info = CachedKey { key_symbol, h1_override: (*key).h1_override, h2_override: (*key).h2_override };
        CachedKey::op_assign(KeyCache::op_index(keys, &raw const (*key).str_), &raw const new_info);
        if (*key).h1_override.to_bool() || (*key).h2_override.to_bool() {
            let actual_hash = Name::hash(key_symbol.op_arrow().op_arrow() as *const Name);
            let mut fake_hash = actual_hash as i32;
            if (*key).h1_override.to_bool() {
                let override_with = (*FakeH1Opt::value(&raw const (*key).h1_override)).value;
                rt::check!(
                    override_with != 0
                        || ((*key).h2_override.to_bool()
                            && (*FakeH2Opt::value(&raw const (*key).h2_override)).value != 0),
                    V8_Fatal,
                    c"override_with == 0 implies key.h2_override && key.h2_override.value().value != 0"
                );
                fake_hash = (override_with.wrapping_shl(kH2Bits as u32) | H2(actual_hash) as u32) as i32;
            }
            if (*key).h2_override.to_bool() {
                // Unset  7 bits belonging to H2:
                fake_hash &= !((1 << kH2Bits) - 1);
                let override_with = (*FakeH2Opt::value(&raw const (*key).h2_override)).value;
                rt::check!(
                    override_with != 0
                        || ((*key).h1_override.to_bool()
                            && (*FakeH1Opt::value(&raw const (*key).h1_override)).value != 0),
                    V8_Fatal,
                    c"override_with == 0 implies key.h1_override && key.h1_override.value().value != 0"
                );
                let _cmp = CmpLTImpl_u8_i32((*FakeH2Opt::value(&raw const (*key).h2_override)).value, 1 << kH2Bits);
                rt::check!(_cmp, V8_Fatal, c"key.h2_override.value().value < 1 << swiss_table::kH2Bits");
                fake_hash |= H2(override_with as u32) as i32;
            }
            // Prepare what to put into the hash field.
            let hash_field = Name::CreateHashFieldValue(fake_hash as u32, name_hash_field_type::kHash);
            let _cmp = CmpNEImpl_u32_i32(hash_field, 0);
            rt::check!(_cmp, V8_Fatal, c"hash_field != 0");
            Name::set_raw_hash_field(key_symbol.op_arrow().op_arrow() as *mut Name, hash_field);
            let _cmp = CmpEQImpl_i32_u32(fake_hash, Name::hash(key_symbol.op_arrow().op_arrow() as *const Name));
            rt::check!(_cmp, V8_Fatal, c"fake_hash == key_symbol->hash()");
        }
        DirectHandle_Name::new_Symbol(key_symbol)
    } else {
        // We've seen this key before. Return the cached version.
        let cached_info: *mut CachedKey = &raw mut (*iter.op_arrow()).second;
        let _cmp =
            CmpEQImpl_FakeH1Opt_ref_FakeH1Opt_ref(&raw const (*cached_info).h1_override, &raw const (*key).h1_override);
        rt::check!(_cmp, V8_Fatal, c"cached_info.h1_override == key.h1_override");
        let _cmp =
            CmpEQImpl_FakeH2Opt_ref_FakeH2Opt_ref(&raw const (*cached_info).h2_override, &raw const (*key).h2_override);
        rt::check!(_cmp, V8_Fatal, c"cached_info.h2_override == key.h2_override");
        DirectHandle_Name::new_Symbol((*cached_info).key_symbol)
    }
}

pub static distinct_property_details: rt::Late<vector_PropertyDetails> = rt::Late::zeroed();

pub unsafe fn start_distinct_property_details() {
    MakeDistinctDetails(distinct_property_details.start());
    rt::at_exit(distinct_property_details.start());
}

pub static kNoValue: rt::Const<optional_string> = rt::Const::new(rt::zeroed());

pub static kNoDetails: rt::Const<optional_PropertyDetails> = rt::Const::new(rt::zeroed());

pub static kNoUint32: rt::Const<optional_u32> = rt::Const::new(rt::zeroed());

pub static kIndexUnknown: rt::Const<optional_InternalIndex> = rt::Const::new(rt::zeroed());

pub static interesting_initial_capacities: rt::Late<vector_u32> = rt::Late::zeroed();

pub unsafe fn start_interesting_initial_capacities() {
    vector_u32::ctor_initializer_list_u32(
        interesting_initial_capacities.start(),
        initializer_list_u32 {
            __begin_: &[
                4u32,
                8,
                16,
                128,
                (1i32 << (size_of::<u16>() * 8)) as u32,
                (1i32 << (size_of::<u16>() * 8 + 1)) as u32,
            ] as *const [u32; 6] as *const u32,
            __size_: 6,
        },
    );
    rt::at_exit(interesting_initial_capacities.start());
}

pub static capacities_for_slow_sanitizer_tests: rt::Late<vector_u32> = rt::Late::zeroed();

pub unsafe fn start_capacities_for_slow_sanitizer_tests() {
    vector_u32::ctor_vector_u32_ref(capacities_for_slow_sanitizer_tests.start(), interesting_initial_capacities.p());
    rt::at_exit(capacities_for_slow_sanitizer_tests.start());
}

pub static capacities_for_slow_debug_tests: rt::Late<vector_u32> = rt::Late::zeroed();

pub unsafe fn start_capacities_for_slow_debug_tests() {
    vector_u32::ctor_vector_u32_ref(capacities_for_slow_debug_tests.start(), interesting_initial_capacities.p());
    rt::at_exit(capacities_for_slow_debug_tests.start());
}

// Wrapping this in a struct makes the tests a bit more readable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeH1 {
    pub value: u32,
}

impl FakeH1 {
    #[inline]
    pub unsafe fn new(value: u32) -> Self { Self { value } }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.value == other.value }
}

// Wrapping this in a struct makes the tests a bit more readable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeH2 {
    pub value: u8,
}

impl FakeH2 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.value == other.value }
}

// Representation of keys used when writing test cases.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Key {
    pub str_: string,
    // If present, contains the value we faked the key's H1 hash with.
    pub h1_override: FakeH1Opt,
    // If present, contains the value we faked the key's H2 hash with.
    pub h2_override: FakeH2Opt,
}

impl rt::Destroy for Key {
    #[inline(always)]
    unsafe fn destroy(this: *mut Key) { Key::dtor(this) }
}

impl Key {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).str_); }
}

// Internal representation of keys. See |create_key_with_hash| for details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachedKey {
    pub key_symbol: Handle_Symbol,
    // If present, contains the value we faked the key's H1 hash with.
    pub h1_override: FakeH1Opt,
    // If present, contains the value we faked the key's H2 hash with.
    pub h2_override: FakeH2Opt,
}

impl CachedKey {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { key_symbol: Handle_Symbol::new(), h1_override: FakeH1Opt::new(), h2_override: FakeH2Opt::new() }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).key_symbol = (*p1).key_symbol;
        (*this).h1_override = (*p1).h1_override;
        (*this).h2_override = (*p1).h2_override;
        this
    }
}

// Abstraction over executing a sequence of operations on a single hash table.
// Actually performing those operations is done by the TestRunner.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSequence_CSATestRunner {
    pub isolate: *mut Isolate,
    pub initial_capacity: u32,
    // Caches keys used in this TestSequence. See |create_key_with_hash| for
    // details.
    pub keys_: KeyCache,
    pub runner_: CSATestRunner,
}

impl rt::Destroy for TestSequence_CSATestRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestSequence_CSATestRunner) { TestSequence_CSATestRunner::dtor(this) }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { KeyCache::dtor(&raw mut (*this).keys_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSequence_RuntimeTestRunner {
    pub isolate: *mut Isolate,
    pub initial_capacity: u32,
    // Caches keys used in this TestSequence. See |create_key_with_hash| for
    // details.
    pub keys_: KeyCache,
    pub runner_: RuntimeTestRunner,
}

impl rt::Destroy for TestSequence_RuntimeTestRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestSequence_RuntimeTestRunner) { TestSequence_RuntimeTestRunner::dtor(this) }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { KeyCache::dtor(&raw mut (*this).keys_); }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, initial_capacity: u32) {
        (*this).isolate = isolate;
        (*this).initial_capacity = initial_capacity;
        (*this).keys_ = KeyCache::new();
        CSATestRunner::ctor(&raw mut (*this).runner_, isolate, initial_capacity, &raw mut (*this).keys_);
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, initial_capacity: u32) {
        (*this).isolate = isolate;
        (*this).initial_capacity = initial_capacity;
        (*this).keys_ = KeyCache::new();
        (*this).runner_ = RuntimeTestRunner::new(isolate, initial_capacity, &raw mut (*this).keys_);
    }
}

impl TestSequence_CSATestRunner {
    // Determines whether or not to run VerifyHeap after each operation. Can make
    // debugging easier.
    pub const kVerifyAfterEachStep: bool = false;
}

impl TestSequence_RuntimeTestRunner {
    pub const kVerifyAfterEachStep: bool = false;
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn Add_DirectHandle_Name(
        this: *mut Self,
        key: DirectHandle_Name,
        value: DirectHandle_Object,
        details: PropertyDetails,
    ) {
        CSATestRunner::Add(&raw mut (*this).runner_, key, value, details);
        if Self::kVerifyAfterEachStep {
            CSATestRunner::VerifyHeap(&raw mut (*this).runner_);
        }
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn Add_DirectHandle_Name(
        this: *mut Self,
        key: DirectHandle_Name,
        value: DirectHandle_Object,
        details: PropertyDetails,
    ) {
        RuntimeTestRunner::Add(&raw mut (*this).runner_, key, value, details);
        if Self::kVerifyAfterEachStep {
            RuntimeTestRunner::VerifyHeap(&raw mut (*this).runner_);
        }
    }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn Add(
        this: *mut Self,
        key: *const Key,
        value: *mut optional_string,
        mut details: optional_PropertyDetails,
    ) {
        if !optional_string::__Cr_to_bool_const_a2d0d(value) {
            optional_string::op_assign_i8_array_ref_0(value, c"dummy_value".as_ptr() as *const [i8; 12]);
        }
        if !details.to_bool() {
            optional_PropertyDetails::op_assign_PropertyDetails_0(
                &raw mut details,
                PropertyDetails::Empty(property_cell_type::kNoCell),
            );
        }
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, key);
        let value_handle = DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory((*this).isolate) as *mut FactoryBase_Factory,
            string::c_str(optional_string::__Cr_value_60a4f(value)),
            allocation_type::kYoung,
        ));
        Self::Add_DirectHandle_Name(this, key_handle, value_handle, *optional_PropertyDetails::value(&raw mut details));
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn Add(
        this: *mut Self,
        key: *const Key,
        value: *mut optional_string,
        mut details: optional_PropertyDetails,
    ) {
        if !optional_string::__Cr_to_bool_const_a2d0d(value) {
            optional_string::op_assign_i8_array_ref_0(value, c"dummy_value".as_ptr() as *const [i8; 12]);
        }
        if !details.to_bool() {
            optional_PropertyDetails::op_assign_PropertyDetails_0(
                &raw mut details,
                PropertyDetails::Empty(property_cell_type::kNoCell),
            );
        }
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, key);
        let value_handle = DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory((*this).isolate) as *mut FactoryBase_Factory,
            string::c_str(optional_string::__Cr_value_60a4f(value)),
            allocation_type::kYoung,
        ));
        Self::Add_DirectHandle_Name(this, key_handle, value_handle, *optional_PropertyDetails::value(&raw mut details));
    }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn UpdateByKey_DirectHandle_Name(
        this: *mut Self,
        key: DirectHandle_Name,
        new_value: DirectHandle_Object,
        new_details: PropertyDetails,
    ) {
        let entry = CSATestRunner::FindEntry(&raw mut (*this).runner_, key);
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        CSATestRunner::Put(&raw mut (*this).runner_, entry, new_value, new_details);
        if Self::kVerifyAfterEachStep {
            CSATestRunner::VerifyHeap(&raw mut (*this).runner_);
        }
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn UpdateByKey_DirectHandle_Name(
        this: *mut Self,
        key: DirectHandle_Name,
        new_value: DirectHandle_Object,
        new_details: PropertyDetails,
    ) {
        let entry = RuntimeTestRunner::FindEntry(&raw mut (*this).runner_, key);
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        RuntimeTestRunner::Put(&raw mut (*this).runner_, entry, new_value, new_details);
        if Self::kVerifyAfterEachStep {
            RuntimeTestRunner::VerifyHeap(&raw mut (*this).runner_);
        }
    }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn UpdateByKey(
        this: *mut Self,
        existing_key: *const Key,
        new_value: *mut string,
        new_details: PropertyDetails,
    ) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, existing_key);
        let value_handle = DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory((*this).isolate) as *mut FactoryBase_Factory,
            string::c_str(new_value),
            allocation_type::kYoung,
        ));
        Self::UpdateByKey_DirectHandle_Name(this, key_handle, value_handle, new_details);
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn UpdateByKey(
        this: *mut Self,
        existing_key: *const Key,
        new_value: *mut string,
        new_details: PropertyDetails,
    ) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, existing_key);
        let value_handle = DirectHandle_Object::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory((*this).isolate) as *mut FactoryBase_Factory,
            string::c_str(new_value),
            allocation_type::kYoung,
        ));
        Self::UpdateByKey_DirectHandle_Name(this, key_handle, value_handle, new_details);
    }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn DeleteByKey_DirectHandle_Name(this: *mut Self, key: DirectHandle_Name) {
        let entry = CSATestRunner::FindEntry(&raw mut (*this).runner_, key);
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        CSATestRunner::Delete(&raw mut (*this).runner_, entry);
        if Self::kVerifyAfterEachStep {
            CSATestRunner::VerifyHeap(&raw mut (*this).runner_);
        }
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn DeleteByKey_DirectHandle_Name(this: *mut Self, key: DirectHandle_Name) {
        let entry = RuntimeTestRunner::FindEntry(&raw mut (*this).runner_, key);
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        RuntimeTestRunner::Delete(&raw mut (*this).runner_, entry);
        if Self::kVerifyAfterEachStep {
            RuntimeTestRunner::VerifyHeap(&raw mut (*this).runner_);
        }
    }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn DeleteByKey(this: *mut Self, existing_key: *const Key) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, existing_key);
        Self::DeleteByKey_DirectHandle_Name(this, key_handle);
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn DeleteByKey(this: *mut Self, existing_key: *const Key) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, existing_key);
        Self::DeleteByKey_DirectHandle_Name(this, key_handle);
    }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn CheckDataAtKey_DirectHandle_Name(
        this: *mut Self,
        key: DirectHandle_Name,
        mut expected_index_opt: optional_InternalIndex,
        mut expected_value_opt: optional_Handle_Object,
        mut expected_details_opt: optional_PropertyDetails,
    ) {
        let actual_index = CSATestRunner::FindEntry(&raw mut (*this).runner_, key);
        if expected_index_opt.to_bool() {
            let _cmp = CmpEQImpl_0611(*optional_InternalIndex::value(&raw mut expected_index_opt), actual_index);
            rt::check!(_cmp, V8_Fatal, c"expected_index_opt.value() == actual_index");
        }
        if actual_index.is_found() {
            let data = CSATestRunner::GetData(&raw mut (*this).runner_, actual_index);
            let _cmp = CmpEQImpl_Tagged_Name_ref_c7ae(
                key.op_deref(),
                TaggedArrayBase_FixedArray_Object::get(
                    data.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    0,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"*key == data->get(0)");
            if expected_value_opt.to_bool() {
                rt::check!(
                    Object::StrictEquals(
                        (*optional_Handle_Object::value(&raw mut expected_value_opt)).op_deref(),
                        TaggedArrayBase_FixedArray_Object::get(
                            data.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            1
                        )
                    ),
                    V8_Fatal,
                    c"Object::StrictEquals(*expected_value_opt.value(), data->get(1))"
                );
            }
            if expected_details_opt.to_bool() {
                let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
                    (*optional_PropertyDetails::value(&raw mut expected_details_opt)).AsSmi(),
                    TaggedArrayBase_FixedArray_Object::get(
                        data.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        2,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"expected_details_opt.value().AsSmi() == data->get(2)");
            }
        }
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn CheckDataAtKey_DirectHandle_Name(
        this: *mut Self,
        key: DirectHandle_Name,
        mut expected_index_opt: optional_InternalIndex,
        mut expected_value_opt: optional_Handle_Object,
        mut expected_details_opt: optional_PropertyDetails,
    ) {
        let actual_index = RuntimeTestRunner::FindEntry(&raw mut (*this).runner_, key);
        if expected_index_opt.to_bool() {
            let _cmp = CmpEQImpl_0611(*optional_InternalIndex::value(&raw mut expected_index_opt), actual_index);
            rt::check!(_cmp, V8_Fatal, c"expected_index_opt.value() == actual_index");
        }
        if actual_index.is_found() {
            let data = RuntimeTestRunner::GetData(&raw mut (*this).runner_, actual_index);
            let _cmp = CmpEQImpl_Tagged_Name_ref_c7ae(
                key.op_deref(),
                TaggedArrayBase_FixedArray_Object::get(
                    data.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    0,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"*key == data->get(0)");
            if expected_value_opt.to_bool() {
                rt::check!(
                    Object::StrictEquals(
                        (*optional_Handle_Object::value(&raw mut expected_value_opt)).op_deref(),
                        TaggedArrayBase_FixedArray_Object::get(
                            data.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            1
                        )
                    ),
                    V8_Fatal,
                    c"Object::StrictEquals(*expected_value_opt.value(), data->get(1))"
                );
            }
            if expected_details_opt.to_bool() {
                let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
                    (*optional_PropertyDetails::value(&raw mut expected_details_opt)).AsSmi(),
                    TaggedArrayBase_FixedArray_Object::get(
                        data.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        2,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"expected_details_opt.value().AsSmi() == data->get(2)");
            }
        }
    }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn CheckDataAtKey(
        this: *mut Self,
        expected_key: *const Key,
        expected_index: optional_InternalIndex,
        expected_value: *mut optional_string,
        expected_details: optional_PropertyDetails,
    ) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, expected_key);
        let mut value_handle_opt = optional_Handle_Object::new();
        if optional_string::__Cr_to_bool_const_a2d0d(expected_value) {
            optional_Handle_Object::op_assign_Handle_String__0(
                &raw mut value_handle_opt,
                FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory((*this).isolate) as *mut FactoryBase_Factory,
                    string::c_str(optional_string::__Cr_value_60a4f(expected_value)),
                    allocation_type::kYoung,
                ),
            );
        }
        Self::CheckDataAtKey_DirectHandle_Name(this, key_handle, expected_index, value_handle_opt, expected_details);
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn CheckDataAtKey(
        this: *mut Self,
        expected_key: *const Key,
        expected_index: optional_InternalIndex,
        expected_value: *mut optional_string,
        expected_details: optional_PropertyDetails,
    ) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, expected_key);
        let mut value_handle_opt = optional_Handle_Object::new();
        if optional_string::__Cr_to_bool_const_a2d0d(expected_value) {
            optional_Handle_Object::op_assign_Handle_String__0(
                &raw mut value_handle_opt,
                FactoryBase_Factory::NewStringFromAsciiChecked(
                    Isolate::factory((*this).isolate) as *mut FactoryBase_Factory,
                    string::c_str(optional_string::__Cr_value_60a4f(expected_value)),
                    allocation_type::kYoung,
                ),
            );
        }
        Self::CheckDataAtKey_DirectHandle_Name(this, key_handle, expected_index, value_handle_opt, expected_details);
    }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn CheckKeyAbsent_DirectHandle_Name(this: *mut Self, key: DirectHandle_Name) {
        rt::check!(
            CSATestRunner::FindEntry(&raw mut (*this).runner_, key).is_not_found(),
            V8_Fatal,
            c"runner_.FindEntry(key).is_not_found()"
        );
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn CheckKeyAbsent_DirectHandle_Name(this: *mut Self, key: DirectHandle_Name) {
        rt::check!(
            RuntimeTestRunner::FindEntry(&raw mut (*this).runner_, key).is_not_found(),
            V8_Fatal,
            c"runner_.FindEntry(key).is_not_found()"
        );
    }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn CheckKeyAbsent(this: *mut Self, expected_key: *const Key) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, expected_key);
        Self::CheckKeyAbsent_DirectHandle_Name(this, key_handle);
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn CheckKeyAbsent(this: *mut Self, expected_key: *const Key) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, expected_key);
        Self::CheckKeyAbsent_DirectHandle_Name(this, key_handle);
    }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn CheckHasKey(this: *mut Self, expected_key: *const Key) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, expected_key);
        rt::check!(
            CSATestRunner::FindEntry(&raw mut (*this).runner_, key_handle).is_found(),
            V8_Fatal,
            c"runner_.FindEntry(key_handle).is_found()"
        );
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn CheckHasKey(this: *mut Self, expected_key: *const Key) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, expected_key);
        rt::check!(
            RuntimeTestRunner::FindEntry(&raw mut (*this).runner_, key_handle).is_found(),
            V8_Fatal,
            c"runner_.FindEntry(key_handle).is_found()"
        );
    }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn CheckCounts(this: *mut Self, capacity: optional_u32, elements: optional_u32, deleted: optional_u32) {
        CSATestRunner::CheckCounts(&raw mut (*this).runner_, capacity, elements, deleted);
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn CheckCounts(this: *mut Self, capacity: optional_u32, elements: optional_u32, deleted: optional_u32) {
        RuntimeTestRunner::CheckCounts(&raw mut (*this).runner_, capacity, elements, deleted);
    }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn CheckEnumerationOrder(this: *mut Self, keys: *const vector_string) {
        CSATestRunner::CheckEnumerationOrder(&raw mut (*this).runner_, keys);
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn CheckEnumerationOrder(this: *mut Self, keys: *const vector_string) {
        RuntimeTestRunner::CheckEnumerationOrder(&raw mut (*this).runner_, keys);
    }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn RehashInplace(this: *mut Self) { CSATestRunner::RehashInplace(&raw mut (*this).runner_); }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn RehashInplace(this: *mut Self) { RuntimeTestRunner::RehashInplace(&raw mut (*this).runner_); }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn Shrink(this: *mut Self) { CSATestRunner::Shrink(&raw mut (*this).runner_); }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn Shrink(this: *mut Self) { RuntimeTestRunner::Shrink(&raw mut (*this).runner_); }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn IsRuntimeTest() -> bool { false }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn IsRuntimeTest() -> bool { true }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn VerifyHeap(this: *mut Self) { CSATestRunner::VerifyHeap(&raw mut (*this).runner_); }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn VerifyHeap(this: *mut Self) { RuntimeTestRunner::VerifyHeap(&raw mut (*this).runner_); }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn boundary_indices(ret: *mut vector_u32, capacity: u32) {
        if capacity == 4 && SwissNameDictionary::MaxUsableCapacity(4) < 4 {
            // If we cannot put 4 entries in a capacity 4 table without resizing, just
            // work with 3 boundary indices.
            vector_u32::ctor_initializer_list_u32(
                ret,
                initializer_list_u32 {
                    __begin_: &[0u32, capacity.wrapping_sub(2), capacity.wrapping_sub(1)] as *const [u32; 3]
                        as *const u32,
                    __size_: 3,
                },
            );
            return;
        }
        vector_u32::ctor_initializer_list_u32(
            ret,
            initializer_list_u32 {
                __begin_: &[0u32, 1, capacity.wrapping_sub(2), capacity.wrapping_sub(1)] as *const [u32; 4]
                    as *const u32,
                __size_: 4,
            },
        );
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn boundary_indices(ret: *mut vector_u32, capacity: u32) {
        if capacity == 4 && SwissNameDictionary::MaxUsableCapacity(4) < 4 {
            // If we cannot put 4 entries in a capacity 4 table without resizing, just
            // work with 3 boundary indices.
            vector_u32::ctor_initializer_list_u32(
                ret,
                initializer_list_u32 {
                    __begin_: &[0u32, capacity.wrapping_sub(2), capacity.wrapping_sub(1)] as *const [u32; 3]
                        as *const u32,
                    __size_: 3,
                },
            );
            return;
        }
        vector_u32::ctor_initializer_list_u32(
            ret,
            initializer_list_u32 {
                __begin_: &[0u32, 1, capacity.wrapping_sub(2), capacity.wrapping_sub(1)] as *const [u32; 4]
                    as *const u32,
                __size_: 4,
            },
        );
    }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn WithAllInterestingInitialCapacities(
        isolate: *mut Isolate,
        manipulate_sequence: *mut __Cr_function_fn_e37d6,
    ) {
        Self::WithInitialCapacities(
            isolate,
            interesting_initial_capacities.p(),
            &mut rt::scoped(__Cr_function_fn_e37d6::new(manipulate_sequence)).0,
        );
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn WithAllInterestingInitialCapacities(
        isolate: *mut Isolate,
        manipulate_sequence: *mut __Cr_function_fn_b5f4b,
    ) {
        Self::WithInitialCapacities(
            isolate,
            interesting_initial_capacities.p(),
            &mut rt::scoped(__Cr_function_fn_b5f4b::new(manipulate_sequence)).0,
        );
    }
}

impl TestSequence_CSATestRunner {
    #[inline]
    pub unsafe fn WithInitialCapacity(
        isolate: *mut Isolate,
        capacity: u32,
        manipulate_sequence: *mut __Cr_function_fn_e37d6,
    ) {
        {
            let mut t_2 = rt::room!([u32; 1]);
            rt::temp!(t_1, vector_u32);
            rt::temp!(t_3, __Cr_function_fn_e37d6);
            vector_u32::ctor_initializer_list_u32(
                t_1.p(),
                initializer_list_u32 {
                    __begin_: {
                        t_2 = [capacity];
                        &raw const t_2
                    } as *const u32,
                    __size_: 1,
                },
            );
            Self::WithInitialCapacities(isolate, t_1.live(), {
                *t_3.p() = __Cr_function_fn_e37d6::new(manipulate_sequence);
                t_3.live()
            });
        }
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn WithInitialCapacity(
        isolate: *mut Isolate,
        capacity: u32,
        manipulate_sequence: *mut __Cr_function_fn_b5f4b,
    ) {
        {
            let mut t_2 = rt::room!([u32; 1]);
            rt::temp!(t_1, vector_u32);
            rt::temp!(t_3, __Cr_function_fn_b5f4b);
            vector_u32::ctor_initializer_list_u32(
                t_1.p(),
                initializer_list_u32 {
                    __begin_: {
                        t_2 = [capacity];
                        &raw const t_2
                    } as *const u32,
                    __size_: 1,
                },
            );
            Self::WithInitialCapacities(isolate, t_1.live(), {
                *t_3.p() = __Cr_function_fn_b5f4b::new(manipulate_sequence);
                t_3.live()
            });
        }
    }
}

impl TestSequence_CSATestRunner {
    // For each capacity in |capacities|, create a TestSequence and run the given
    // function on it.
    #[inline]
    pub unsafe fn WithInitialCapacities(
        isolate: *mut Isolate,
        capacities: *const vector_u32,
        manipulate_sequence: *mut __Cr_function_fn_e37d6,
    ) {
        for capacity in rt::values(vector_u32::begin_const(capacities).__i_, vector_u32::end_const(capacities).__i_) {
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::large!(s, Self);
            Self::ctor(s, isolate, capacity);
            let _s = rt::guard(s);
            __Cr_function_fn_e37d6::call(manipulate_sequence, s);
        }
    }
}

impl TestSequence_RuntimeTestRunner {
    #[inline]
    pub unsafe fn WithInitialCapacities(
        isolate: *mut Isolate,
        capacities: *const vector_u32,
        manipulate_sequence: *mut __Cr_function_fn_b5f4b,
    ) {
        for capacity in rt::values(vector_u32::begin_const(capacities).__i_, vector_u32::end_const(capacities).__i_) {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let mut s = rt::room!(Self);
            Self::ctor(&raw mut s, isolate, capacity);
            let _s = rt::guard(&raw mut s);
            __Cr_function_fn_b5f4b::call(manipulate_sequence, &raw mut s);
        }
    }
}
