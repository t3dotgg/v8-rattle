// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-name-dictionary-infra.cc, test/unittests/objects/swiss-name-dictionary-infra.h

use crate::lib::__functional::function::{__Cr_function_fn_b5f4b, __Cr_function_fn_e37d6};
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_string_0};
use crate::lib::__vector::vector::{vector_BigO, vector_PropertyDetails, vector_string};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::string;
use crate::lib::unordered_map::{KeyCache, __Cr_op_eq_T_T_95895};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97, base_CmpEQImpl_i32_T_443_64a3b};
use crate::src::common::globals::allocation_type;
use crate::src::copies::base::logging::{CmpEQImpl_0611, CmpLTImpl_u8_i32, CmpNEImpl_u32_i32};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::name::{Name, Symbol, name_hash_field_type};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, NONE, PropertyAttributesFromInt, PropertyConstness, PropertyDetails, PropertyKind,
    READ_ONLY, property_cell_type, property_constness, property_kind,
};
use crate::src::objects::string::String_;
use crate::src::objects::swiss_hash_table_helpers::{H2, kH2Bits};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::Tagged_Union_String__Undefined;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref;
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_FakeH1Opt_ref_FakeH1Opt_ref, CmpEQImpl_FakeH2Opt_ref_FakeH2Opt_ref,
};
use crate::test_::unittests::objects::swiss_name_dictionary_csa_unittest::CSATestRunner;
use crate::test_::unittests::objects::swiss_name_dictionary_unittest::RuntimeTestRunner;

pub unsafe fn MakeDistinctDetails(ret: *mut vector_PropertyDetails) {
    vector_PropertyDetails::__Cr_ctor_usize_T_653eb(ret, 32, &PropertyDetails::Empty(property_cell_type::kNoCell));
    let _result = rt::guard(ret);
    let mut i: i32 = 0;
    {
        let mut t_1 = rt::room!([PropertyKind; 2]);
        *(&raw mut t_1 as *mut PropertyKind) = property_kind::kAccessor;
        *(&raw mut t_1 as *mut PropertyKind).add(1) = property_kind::kAccessor;
        let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const PropertyKind, __size_: 2 };
        for kind in rt::values(range_1.begin(), range_1.end()) {
            {
                let mut t_2 = rt::room!([PropertyConstness; 2]);
                *(&raw mut t_2 as *mut PropertyConstness) = property_constness::kConst;
                *(&raw mut t_2 as *mut PropertyConstness).add(1) = property_constness::kMutable;
                let range_2 =
                    initializer_list::<i32> { __begin_: &raw mut t_2 as *const PropertyConstness, __size_: 2 };
                for constness in rt::values(range_2.begin(), range_2.end()) {
                    {
                        let mut t_3 = rt::room!([bool; 2]);
                        *(&raw mut t_3 as *mut bool) = true;
                        *(&raw mut t_3 as *mut bool).add(1) = false;
                        let range_3 = initializer_list::<bool> { __begin_: &raw mut t_3 as *const bool, __size_: 2 };
                        for writeable in rt::values(range_3.begin(), range_3.end()) {
                            {
                                let mut t_4 = rt::room!([bool; 2]);
                                *(&raw mut t_4 as *mut bool) = true;
                                *(&raw mut t_4 as *mut bool).add(1) = false;
                                let range_4 =
                                    initializer_list::<bool> { __begin_: &raw mut t_4 as *const bool, __size_: 2 };
                                for enumerable in rt::values(range_4.begin(), range_4.end()) {
                                    {
                                        let mut t_5 = rt::room!([bool; 2]);
                                        *(&raw mut t_5 as *mut bool) = true;
                                        *(&raw mut t_5 as *mut bool).add(1) = false;
                                        let range_5 = initializer_list::<bool> {
                                            __begin_: &raw mut t_5 as *const bool,
                                            __size_: 2,
                                        };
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
    core::mem::forget(_result);
}

/// To enable more specific testing, we allow overriding the H1 and H2 hashes for
/// a key before adding it to the SwissNameDictionary. The necessary overriding
/// of the stored hash happens here. Symbols are compared by identity, we cache
/// the Symbol associated with each std::string key. This means that using
/// "my_key" twice in the same TestSequence will return the same Symbol
/// associated with "my_key" both times. This also means that within a given
/// TestSequence, we cannot use the same (std::string) key with different faked
/// hashes.
pub unsafe fn CreateKeyWithHash(isolate: *mut Isolate, keys: *mut KeyCache, key: *const Key) -> DirectHandle<Name> {
    let iter = KeyCache::__Cr_find_string_ref_58c91(keys, &raw const (*key).str_);
    let key_symbol: Handle<Symbol>;
    if __Cr_op_eq_T_T_95895::<string, CachedKey>(iter, KeyCache::end(keys)) {
        // We haven't seen the given string as a key in the current
        // TestSequence. Create it, fake its hash if requested and cache it.

        key_symbol = Factory::NewSymbol(Isolate::factory(isolate), allocation_type::kOld);
        // We use the description field to store the original string key for
        // debugging.
        let description = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                string::__Cr_c_str_const_e0295(&raw const (*key).str_),
                allocation_type::kYoung,
            ),
        );
        Symbol::set_description(
            key_symbol.internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Union_String__Undefined::internal_new_T_674_418ab::<String_>(
                description.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
        let new_info = CachedKey { key_symbol, h1_override: (*key).h1_override, h2_override: (*key).h2_override };
        CachedKey::op_assign(
            KeyCache::__Cr_op_index_string_ref_1d59e(keys, &raw const (*key).str_),
            &raw const new_info,
        );
        if (*key).h1_override.__Cr_to_bool_const_b2e93() || (*key).h2_override.__Cr_to_bool_const_b2e93() {
            let actual_hash = Name::hash(key_symbol.internal_op_arrow_const_e867b().op_arrow() as *const Name);
            let mut fake_hash = actual_hash as i32;
            if (*key).h1_override.__Cr_to_bool_const_b2e93() {
                let override_with =
                    (*__Cr_optional_15d95::<FakeH1>::__Cr_value_const_f94f7(&raw const (*key).h1_override)).value;
                // We cannot override h1 with 0 unless we also override h2 with a
                // non-zero value. Otherwise, the overall hash may become 0 (which is
                // forbidden) based on the (nondeterministic) choice of h2.
                rt::check!(
                    override_with != 0
                        || ((*key).h2_override.__Cr_to_bool_const_b2e93()
                            && (*__Cr_optional_15d95::<FakeH2>::__Cr_value_const_f94f7(&raw const (*key).h2_override))
                                .value
                                != 0),
                    V8_Fatal,
                    c"override_with == 0 implies key.h2_override && key.h2_override.value().value != 0"
                );
                fake_hash = (override_with.wrapping_shl(kH2Bits as u32) | H2(actual_hash) as u32) as i32;
            }
            if (*key).h2_override.__Cr_to_bool_const_b2e93() {
                // Unset  7 bits belonging to H2:
                fake_hash &= !((1 << kH2Bits) - 1);
                let override_with =
                    (*__Cr_optional_15d95::<FakeH2>::__Cr_value_const_f94f7(&raw const (*key).h2_override)).value;
                // Same as above, but for h2: Prevent accidentally creating 0 fake hash.
                rt::check!(
                    override_with != 0
                        || ((*key).h1_override.__Cr_to_bool_const_b2e93()
                            && (*__Cr_optional_15d95::<FakeH1>::__Cr_value_const_f94f7(&raw const (*key).h1_override))
                                .value
                                != 0),
                    V8_Fatal,
                    c"override_with == 0 implies key.h1_override && key.h1_override.value().value != 0"
                );
                let _cmp = CmpLTImpl_u8_i32(
                    (*__Cr_optional_15d95::<FakeH2>::__Cr_value_const_f94f7(&raw const (*key).h2_override)).value,
                    1 << kH2Bits,
                );
                rt::check!(_cmp, V8_Fatal, c"key.h2_override.value().value < 1 << swiss_table::kH2Bits");
                fake_hash |= H2(override_with as u32) as i32;
            }
            // Prepare what to put into the hash field.
            let hash_field = Name::CreateHashFieldValue(fake_hash as u32, name_hash_field_type::kHash);
            let _cmp = CmpNEImpl_u32_i32(hash_field, 0);
            rt::check!(_cmp, V8_Fatal, c"hash_field != 0");
            Name::set_raw_hash_field(key_symbol.internal_op_arrow_const_e867b().op_arrow() as *mut Name, hash_field);
            let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
                fake_hash,
                Name::hash(key_symbol.internal_op_arrow_const_e867b().op_arrow() as *const Name),
            );
            rt::check!(_cmp, V8_Fatal, c"fake_hash == key_symbol->hash()");
        }
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(key_symbol)
    } else {
        // We've seen this key before. Return the cached version.
        let cached_info = &raw mut (*iter.op_arrow()).second;
        // Internal consistency check: Make sure that we didn't request something
        // else w.r.t. hash faking when using this key before. If so, the test case
        // would make inconsistent assumptions about how the hashes should be faked
        // and be broken.
        let _cmp =
            CmpEQImpl_FakeH1Opt_ref_FakeH1Opt_ref(&raw const (*cached_info).h1_override, &raw const (*key).h1_override);
        rt::check!(_cmp, V8_Fatal, c"cached_info.h1_override == key.h1_override");
        let _cmp =
            CmpEQImpl_FakeH2Opt_ref_FakeH2Opt_ref(&raw const (*cached_info).h2_override, &raw const (*key).h2_override);
        rt::check!(_cmp, V8_Fatal, c"cached_info.h2_override == key.h2_override");
        DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>((*cached_info).key_symbol)
    }
}

pub static distinct_property_details: rt::Late<vector_PropertyDetails> = rt::Late::zeroed();

pub unsafe fn start_distinct_property_details() {
    MakeDistinctDetails(distinct_property_details.start());
    rt::at_exit!(distinct_property_details.start());
}

pub static kNoValue: rt::Const<__Cr_optional_695cf<string, __optional_move_base_string_0>> =
    rt::Const::new(rt::zeroed());

pub static kNoDetails: rt::Const<__Cr_optional_15d95<PropertyDetails>> = rt::Const::new(rt::zeroed());

pub static kNoUint32: rt::Const<__Cr_optional_15d95<u32>> = rt::Const::new(rt::zeroed());

pub static kIndexUnknown: rt::Const<__Cr_optional_15d95<InternalIndex>> = rt::Const::new(rt::zeroed());

pub static interesting_initial_capacities: rt::Late<vector_BigO> = rt::Late::zeroed();

pub unsafe fn start_interesting_initial_capacities() {
    vector_BigO::__Cr_ctor_T_494ed(
        interesting_initial_capacities.start(),
        initializer_list::<u32> {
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
    rt::at_exit!(interesting_initial_capacities.start());
}

pub static capacities_for_slow_sanitizer_tests: rt::Late<vector_BigO> = rt::Late::zeroed();

pub unsafe fn start_capacities_for_slow_sanitizer_tests() {
    vector_BigO::__Cr_ctor_T_b7b0f(capacities_for_slow_sanitizer_tests.start(), interesting_initial_capacities.p());
    rt::at_exit!(capacities_for_slow_sanitizer_tests.start());
}

pub static capacities_for_slow_debug_tests: rt::Late<vector_BigO> = rt::Late::zeroed();

pub unsafe fn start_capacities_for_slow_debug_tests() {
    vector_BigO::__Cr_ctor_T_b7b0f(capacities_for_slow_debug_tests.start(), interesting_initial_capacities.p());
    rt::at_exit!(capacities_for_slow_debug_tests.start());
}

/// Wrapping this in a struct makes the tests a bit more readable.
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

/// Wrapping this in a struct makes the tests a bit more readable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeH2 {
    pub value: u8,
}

impl FakeH2 {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.value == other.value }
}

/// Representation of keys used when writing test cases.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Key {
    pub str_: string,
    /// If present, contains the value we faked the key's H1 hash with.
    pub h1_override: __Cr_optional_15d95<FakeH1>,
    /// If present, contains the value we faked the key's H2 hash with.
    pub h2_override: __Cr_optional_15d95<FakeH2>,
}

impl rt::Destroy for Key {
    #[inline(always)]
    unsafe fn destroy(this: *mut Key) { Key::dtor(this) }
}

impl Key {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::__Cr_dtor_8796b(&raw mut (*this).str_); }
}

/// Internal representation of keys. See |create_key_with_hash| for details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachedKey {
    pub key_symbol: Handle<Symbol>,
    /// If present, contains the value we faked the key's H1 hash with.
    pub h1_override: __Cr_optional_15d95<FakeH1>,
    /// If present, contains the value we faked the key's H2 hash with.
    pub h2_override: __Cr_optional_15d95<FakeH2>,
}

impl CachedKey {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            key_symbol: Handle::<Symbol>::new(),
            h1_override: __Cr_optional_15d95::<FakeH1>::__Cr_new_0c043(),
            h2_override: __Cr_optional_15d95::<FakeH2>::__Cr_new_0c043(),
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).key_symbol = (*p1).key_symbol;
        (*this).h1_override = (*p1).h1_override;
        (*this).h2_override = (*p1).h2_override;
        this
    }
}

/// Abstraction over executing a sequence of operations on a single hash table.
/// Actually performing those operations is done by the TestRunner.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSequence<TestRunner> {
    pub isolate: *mut Isolate,
    pub initial_capacity: u32,
    /// Caches keys used in this TestSequence. See |create_key_with_hash| for
    /// details.
    pub keys_: KeyCache,
    pub runner_: TestRunner,
}

impl<TestRunner: Copy> rt::Destroy for TestSequence<TestRunner> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestSequence<TestRunner>) { TestSequence::<TestRunner>::dtor(this) }
}

impl<TestRunner: Copy> TestSequence<TestRunner> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { KeyCache::__Cr_dtor_6a15f(&raw mut (*this).keys_); }

    #[inline]
    pub unsafe fn IsRuntimeTest<const N: bool>() -> bool { N }

    #[inline]
    pub unsafe fn boundary_indices(ret: *mut vector_BigO, capacity: u32) {
        if capacity == 4 && SwissNameDictionary::MaxUsableCapacity(4) < 4 {
            // If we cannot put 4 entries in a capacity 4 table without resizing, just
            // work with 3 boundary indices.
            vector_BigO::__Cr_ctor_T_494ed(
                ret,
                initializer_list::<u32> {
                    __begin_: &[0u32, capacity.wrapping_sub(2), capacity.wrapping_sub(1)] as *const [u32; 3]
                        as *const u32,
                    __size_: 3,
                },
            );
            return;
        }
        vector_BigO::__Cr_ctor_T_494ed(
            ret,
            initializer_list::<u32> {
                __begin_: &[0u32, 1, capacity.wrapping_sub(2), capacity.wrapping_sub(1)] as *const [u32; 4]
                    as *const u32,
                __size_: 4,
            },
        );
    }
}

impl TestSequence<CSATestRunner> {
    #[inline]
    pub unsafe fn test_swiss_hash_table_ctor_Isolate_ptr_u32_57c41(
        this: *mut Self,
        isolate: *mut Isolate,
        initial_capacity: u32,
    ) {
        (*this).isolate = isolate;
        (*this).initial_capacity = initial_capacity;
        (*this).keys_ = KeyCache::new();
        CSATestRunner::ctor(&raw mut (*this).runner_, isolate, initial_capacity, &raw mut (*this).keys_);
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_Add_DirectHandle_Name_DirectHandle_Object_PropertyD_a3b6f(
        this: *mut Self,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) {
        CSATestRunner::Add(&raw mut (*this).runner_, key, value, details);
        if kVerifyAfterEachStep {
            CSATestRunner::VerifyHeap(&raw mut (*this).runner_);
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_4a871(
        this: *mut Self,
        key: *const Key,
        value: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
        mut details: __Cr_optional_15d95<PropertyDetails>,
    ) {
        if !__Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_to_bool_const_a5a8d(value) {
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::op_assign_i8_array_ref_0(
                value,
                c"dummy_value".as_ptr() as *const [i8; 12],
            );
        }
        if !details.__Cr_to_bool_const_b2e93() {
            __Cr_optional_15d95::<PropertyDetails>::__Cr_op_assign_T_444_1bbeb(
                &raw mut details,
                PropertyDetails::Empty(property_cell_type::kNoCell),
            );
        }
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, key);
        let value_handle = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                string::__Cr_c_str_const_e0295(
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_cdb01(value),
                ),
                allocation_type::kYoung,
            ),
        );
        Self::test_swiss_hash_table_Add_DirectHandle_Name_DirectHandle_Object_PropertyD_a3b6f(
            this,
            key_handle,
            value_handle,
            *__Cr_optional_15d95::<PropertyDetails>::__Cr_value_f7c19(&raw mut details),
        );
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_UpdateByKey_DirectHandle_Name_DirectHandle_Object_PropertyD_c76bc(
        this: *mut Self,
        key: DirectHandle<Name>,
        new_value: DirectHandle<Object>,
        new_details: PropertyDetails,
    ) {
        let entry = CSATestRunner::FindEntry(&raw mut (*this).runner_, key);
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        CSATestRunner::Put(&raw mut (*this).runner_, entry, new_value, new_details);
        if kVerifyAfterEachStep {
            CSATestRunner::VerifyHeap(&raw mut (*this).runner_);
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_UpdateByKey_Key_ref_string_PropertyDetails_bd3a9(
        this: *mut Self,
        existing_key: *const Key,
        new_value: *mut string,
        new_details: PropertyDetails,
    ) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, existing_key);
        let value_handle = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                string::__Cr_c_str_const_e0295(new_value),
                allocation_type::kYoung,
            ),
        );
        Self::test_swiss_hash_table_UpdateByKey_DirectHandle_Name_DirectHandle_Object_PropertyD_c76bc(
            this,
            key_handle,
            value_handle,
            new_details,
        );
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_DeleteByKey_DirectHandle_Name_424b2(this: *mut Self, key: DirectHandle<Name>) {
        let entry = CSATestRunner::FindEntry(&raw mut (*this).runner_, key);
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        CSATestRunner::Delete(&raw mut (*this).runner_, entry);
        if kVerifyAfterEachStep {
            CSATestRunner::VerifyHeap(&raw mut (*this).runner_);
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_DeleteByKey_Key_ref_e1f93(this: *mut Self, existing_key: *const Key) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, existing_key);
        Self::test_swiss_hash_table_DeleteByKey_DirectHandle_Name_424b2(this, key_handle);
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_a1e31(
        this: *mut Self,
        key: DirectHandle<Name>,
        mut expected_index_opt: __Cr_optional_15d95<InternalIndex>,
        mut expected_value_opt: __Cr_optional_15d95<Handle<Object>>,
        mut expected_details_opt: __Cr_optional_15d95<PropertyDetails>,
    ) {
        let actual_index = CSATestRunner::FindEntry(&raw mut (*this).runner_, key);
        if expected_index_opt.__Cr_to_bool_const_b2e93() {
            let _cmp = CmpEQImpl_0611(
                *__Cr_optional_15d95::<InternalIndex>::__Cr_value_f7c19(&raw mut expected_index_opt),
                actual_index,
            );
            rt::check!(_cmp, V8_Fatal, c"expected_index_opt.value() == actual_index");
        }
        if actual_index.is_found() {
            let data = CSATestRunner::GetData(&raw mut (*this).runner_, actual_index);
            let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97::<Name>(
                key.internal_op_deref_const_6bcd5(),
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    data.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    0,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"*key == data->get(0)");
            if expected_value_opt.__Cr_to_bool_const_b2e93() {
                rt::check!(
                    Object::StrictEquals(
                        (*__Cr_optional_15d95::<Handle<Object>>::__Cr_value_f7c19(&raw mut expected_value_opt))
                            .internal_op_deref_const_2e33d(),
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            data.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            1
                        )
                    ),
                    V8_Fatal,
                    c"Object::StrictEquals(*expected_value_opt.value(), data->get(1))"
                );
            }
            if expected_details_opt.__Cr_to_bool_const_b2e93() {
                let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
                    (*__Cr_optional_15d95::<PropertyDetails>::__Cr_value_f7c19(&raw mut expected_details_opt)).AsSmi(),
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        data.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        2,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"expected_details_opt.value().AsSmi() == data->get(2)");
            }
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__d87d8(
        this: *mut Self,
        expected_key: *const Key,
        expected_index: __Cr_optional_15d95<InternalIndex>,
        expected_value: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
        expected_details: __Cr_optional_15d95<PropertyDetails>,
    ) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, expected_key);
        let mut value_handle_opt = __Cr_optional_15d95::<Handle<Object>>::__Cr_new_0c043();
        if __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_to_bool_const_a5a8d(expected_value) {
            __Cr_optional_15d95::<Handle<Object>>::op_assign_Handle_String__0(
                &raw mut value_handle_opt,
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                    string::__Cr_c_str_const_e0295(
                        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_cdb01(expected_value),
                    ),
                    allocation_type::kYoung,
                ),
            );
        }
        Self::test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_a1e31(
            this,
            key_handle,
            expected_index,
            value_handle_opt,
            expected_details,
        );
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_CheckKeyAbsent_DirectHandle_Name_53829(
        this: *mut Self,
        key: DirectHandle<Name>,
    ) {
        rt::check!(
            CSATestRunner::FindEntry(&raw mut (*this).runner_, key).is_not_found(),
            V8_Fatal,
            c"runner_.FindEntry(key).is_not_found()"
        );
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_CheckKeyAbsent_Key_ref_53fce(this: *mut Self, expected_key: *const Key) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, expected_key);
        Self::test_swiss_hash_table_CheckKeyAbsent_DirectHandle_Name_53829(this, key_handle);
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_CheckHasKey_Key_ref_5ecbf(this: *mut Self, expected_key: *const Key) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, expected_key);
        rt::check!(
            CSATestRunner::FindEntry(&raw mut (*this).runner_, key_handle).is_found(),
            V8_Fatal,
            c"runner_.FindEntry(key_handle).is_found()"
        );
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_792c8(
        this: *mut Self,
        capacity: __Cr_optional_15d95<u32>,
        elements: __Cr_optional_15d95<u32>,
        deleted: __Cr_optional_15d95<u32>,
    ) {
        CSATestRunner::CheckCounts(&raw mut (*this).runner_, capacity, elements, deleted);
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_CheckEnumerationOrder_vector_string_ref_c67b3(
        this: *mut Self,
        keys: *const vector_string,
    ) {
        CSATestRunner::CheckEnumerationOrder(&raw mut (*this).runner_, keys);
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_RehashInplace_b6796(this: *mut Self) {
        CSATestRunner::RehashInplace(&raw mut (*this).runner_);
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_Shrink_30680(this: *mut Self) {
        CSATestRunner::Shrink(&raw mut (*this).runner_);
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_VerifyHeap_a5610(this: *mut Self) {
        CSATestRunner::VerifyHeap(&raw mut (*this).runner_);
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_WithAllInterestingInitialCapacities_Isolate_ptr_function_fn_ae1e3(
        isolate: *mut Isolate,
        manipulate_sequence: *mut __Cr_function_fn_e37d6,
    ) {
        Self::test_swiss_hash_table_WithInitialCapacities_Isolate_ptr_vector_u32_ref_function_fn_49631(
            isolate,
            interesting_initial_capacities.p(),
            &mut rt::scoped(__Cr_function_fn_e37d6::__Cr_new_function_fn_ref_b767e(manipulate_sequence)).0,
        );
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_ef9b0(
        isolate: *mut Isolate,
        capacity: u32,
        manipulate_sequence: *mut __Cr_function_fn_e37d6,
    ) {
        {
            let mut t_2 = rt::room!([u32; 1]);
            rt::temp!(t_1, vector_BigO);
            rt::temp!(t_3, __Cr_function_fn_e37d6);
            vector_BigO::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<u32> {
                    __begin_: {
                        t_2 = [capacity];
                        &raw const t_2
                    } as *const u32,
                    __size_: 1,
                },
            );
            Self::test_swiss_hash_table_WithInitialCapacities_Isolate_ptr_vector_u32_ref_function_fn_49631(
                isolate,
                t_1.live(),
                {
                    *t_3.p() = __Cr_function_fn_e37d6::__Cr_new_function_fn_ref_b767e(manipulate_sequence);
                    t_3.live()
                },
            );
        }
    }

    /// For each capacity in |capacities|, create a TestSequence and run the given
    /// function on it.
    #[inline]
    pub unsafe fn test_swiss_hash_table_WithInitialCapacities_Isolate_ptr_vector_u32_ref_function_fn_49631(
        isolate: *mut Isolate,
        capacities: *const vector_BigO,
        manipulate_sequence: *mut __Cr_function_fn_e37d6,
    ) {
        for capacity in rt::values(vector_BigO::begin_const(capacities).__i_, vector_BigO::end_const(capacities).__i_) {
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::local!(s, Self);
            Self::test_swiss_hash_table_ctor_Isolate_ptr_u32_57c41(s, isolate, capacity);
            let _s = rt::guard(s);
            __Cr_function_fn_e37d6::__Cr_call_T_const_fdabb(manipulate_sequence, s);
        }
    }
}

impl TestSequence<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn test_swiss_hash_table_ctor_Isolate_ptr_u32_2a8dc(
        this: *mut Self,
        isolate: *mut Isolate,
        initial_capacity: u32,
    ) {
        (*this).isolate = isolate;
        (*this).initial_capacity = initial_capacity;
        (*this).keys_ = KeyCache::new();
        (*this).runner_ = RuntimeTestRunner::new(isolate, initial_capacity, &raw mut (*this).keys_);
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_Add_DirectHandle_Name_DirectHandle_Object_PropertyD_f2191(
        this: *mut Self,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) {
        RuntimeTestRunner::Add(&raw mut (*this).runner_, key, value, details);
        if kVerifyAfterEachStep {
            RuntimeTestRunner::VerifyHeap(&raw mut (*this).runner_);
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_Add_Key_ref_optional_string_optional_PropertyDetail_31591(
        this: *mut Self,
        key: *const Key,
        value: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
        mut details: __Cr_optional_15d95<PropertyDetails>,
    ) {
        if !__Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_to_bool_const_a5a8d(value) {
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::op_assign_i8_array_ref_0(
                value,
                c"dummy_value".as_ptr() as *const [i8; 12],
            );
        }
        if !details.__Cr_to_bool_const_b2e93() {
            __Cr_optional_15d95::<PropertyDetails>::__Cr_op_assign_T_444_1bbeb(
                &raw mut details,
                PropertyDetails::Empty(property_cell_type::kNoCell),
            );
        }
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, key);
        let value_handle = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                string::__Cr_c_str_const_e0295(
                    __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_cdb01(value),
                ),
                allocation_type::kYoung,
            ),
        );
        Self::test_swiss_hash_table_Add_DirectHandle_Name_DirectHandle_Object_PropertyD_f2191(
            this,
            key_handle,
            value_handle,
            *__Cr_optional_15d95::<PropertyDetails>::__Cr_value_f7c19(&raw mut details),
        );
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_UpdateByKey_DirectHandle_Name_DirectHandle_Object_PropertyD_41bc2(
        this: *mut Self,
        key: DirectHandle<Name>,
        new_value: DirectHandle<Object>,
        new_details: PropertyDetails,
    ) {
        let entry = RuntimeTestRunner::FindEntry(&raw mut (*this).runner_, key);
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        RuntimeTestRunner::Put(&raw mut (*this).runner_, entry, new_value, new_details);
        if kVerifyAfterEachStep {
            RuntimeTestRunner::VerifyHeap(&raw mut (*this).runner_);
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_UpdateByKey_Key_ref_string_PropertyDetails_66f10(
        this: *mut Self,
        existing_key: *const Key,
        new_value: *mut string,
        new_details: PropertyDetails,
    ) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, existing_key);
        let value_handle = DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                string::__Cr_c_str_const_e0295(new_value),
                allocation_type::kYoung,
            ),
        );
        Self::test_swiss_hash_table_UpdateByKey_DirectHandle_Name_DirectHandle_Object_PropertyD_41bc2(
            this,
            key_handle,
            value_handle,
            new_details,
        );
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_DeleteByKey_DirectHandle_Name_bebe7(this: *mut Self, key: DirectHandle<Name>) {
        let entry = RuntimeTestRunner::FindEntry(&raw mut (*this).runner_, key);
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        RuntimeTestRunner::Delete(&raw mut (*this).runner_, entry);
        if kVerifyAfterEachStep {
            RuntimeTestRunner::VerifyHeap(&raw mut (*this).runner_);
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_DeleteByKey_Key_ref_c6263(this: *mut Self, existing_key: *const Key) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, existing_key);
        Self::test_swiss_hash_table_DeleteByKey_DirectHandle_Name_bebe7(this, key_handle);
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_8684b(
        this: *mut Self,
        key: DirectHandle<Name>,
        mut expected_index_opt: __Cr_optional_15d95<InternalIndex>,
        mut expected_value_opt: __Cr_optional_15d95<Handle<Object>>,
        mut expected_details_opt: __Cr_optional_15d95<PropertyDetails>,
    ) {
        let actual_index = RuntimeTestRunner::FindEntry(&raw mut (*this).runner_, key);
        if expected_index_opt.__Cr_to_bool_const_b2e93() {
            let _cmp = CmpEQImpl_0611(
                *__Cr_optional_15d95::<InternalIndex>::__Cr_value_f7c19(&raw mut expected_index_opt),
                actual_index,
            );
            rt::check!(_cmp, V8_Fatal, c"expected_index_opt.value() == actual_index");
        }
        if actual_index.is_found() {
            let data = RuntimeTestRunner::GetData(&raw mut (*this).runner_, actual_index);
            let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97::<Name>(
                key.internal_op_deref_const_6bcd5(),
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    data.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase_FixedArray_Object,
                    0,
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"*key == data->get(0)");
            if expected_value_opt.__Cr_to_bool_const_b2e93() {
                rt::check!(
                    Object::StrictEquals(
                        (*__Cr_optional_15d95::<Handle<Object>>::__Cr_value_f7c19(&raw mut expected_value_opt))
                            .internal_op_deref_const_2e33d(),
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            data.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            1
                        )
                    ),
                    V8_Fatal,
                    c"Object::StrictEquals(*expected_value_opt.value(), data->get(1))"
                );
            }
            if expected_details_opt.__Cr_to_bool_const_b2e93() {
                let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
                    (*__Cr_optional_15d95::<PropertyDetails>::__Cr_value_f7c19(&raw mut expected_details_opt)).AsSmi(),
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        data.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        2,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"expected_details_opt.value().AsSmi() == data->get(2)");
            }
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_CheckDataAtKey_Key_ref_optional_InternalIndex_optional_string__4308d(
        this: *mut Self,
        expected_key: *const Key,
        expected_index: __Cr_optional_15d95<InternalIndex>,
        expected_value: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
        expected_details: __Cr_optional_15d95<PropertyDetails>,
    ) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, expected_key);
        let mut value_handle_opt = __Cr_optional_15d95::<Handle<Object>>::__Cr_new_0c043();
        if __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_to_bool_const_a5a8d(expected_value) {
            __Cr_optional_15d95::<Handle<Object>>::op_assign_Handle_String__0(
                &raw mut value_handle_opt,
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                    string::__Cr_c_str_const_e0295(
                        __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_value_cdb01(expected_value),
                    ),
                    allocation_type::kYoung,
                ),
            );
        }
        Self::test_swiss_hash_table_CheckDataAtKey_DirectHandle_Name_optional_InternalIndex_option_8684b(
            this,
            key_handle,
            expected_index,
            value_handle_opt,
            expected_details,
        );
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_CheckKeyAbsent_DirectHandle_Name_9a693(
        this: *mut Self,
        key: DirectHandle<Name>,
    ) {
        rt::check!(
            RuntimeTestRunner::FindEntry(&raw mut (*this).runner_, key).is_not_found(),
            V8_Fatal,
            c"runner_.FindEntry(key).is_not_found()"
        );
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_CheckKeyAbsent_Key_ref_750d3(this: *mut Self, expected_key: *const Key) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, expected_key);
        Self::test_swiss_hash_table_CheckKeyAbsent_DirectHandle_Name_9a693(this, key_handle);
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_CheckHasKey_Key_ref_bf433(this: *mut Self, expected_key: *const Key) {
        let key_handle = CreateKeyWithHash((*this).isolate, &raw mut (*this).keys_, expected_key);
        rt::check!(
            RuntimeTestRunner::FindEntry(&raw mut (*this).runner_, key_handle).is_found(),
            V8_Fatal,
            c"runner_.FindEntry(key_handle).is_found()"
        );
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_CheckCounts_optional_u32_optional_u32_optional_u32_6e88c(
        this: *mut Self,
        capacity: __Cr_optional_15d95<u32>,
        elements: __Cr_optional_15d95<u32>,
        deleted: __Cr_optional_15d95<u32>,
    ) {
        RuntimeTestRunner::CheckCounts(&raw mut (*this).runner_, capacity, elements, deleted);
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_CheckEnumerationOrder_vector_string_ref_05a9c(
        this: *mut Self,
        keys: *const vector_string,
    ) {
        RuntimeTestRunner::CheckEnumerationOrder(&raw mut (*this).runner_, keys);
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_RehashInplace_9bb69(this: *mut Self) {
        RuntimeTestRunner::RehashInplace(&raw mut (*this).runner_);
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_Shrink_02de1(this: *mut Self) {
        RuntimeTestRunner::Shrink(&raw mut (*this).runner_);
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_VerifyHeap_5077f(this: *mut Self) {
        RuntimeTestRunner::VerifyHeap(&raw mut (*this).runner_);
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_WithAllInterestingInitialCapacities_Isolate_ptr_function_fn_614bf(
        isolate: *mut Isolate,
        manipulate_sequence: *mut __Cr_function_fn_b5f4b,
    ) {
        Self::test_swiss_hash_table_WithInitialCapacities_Isolate_ptr_vector_u32_ref_function_fn_ad24d(
            isolate,
            interesting_initial_capacities.p(),
            &mut rt::scoped(__Cr_function_fn_b5f4b::__Cr_new_function_fn_ref_c6d61(manipulate_sequence)).0,
        );
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_WithInitialCapacity_Isolate_ptr_u32_function_fn_e9c2b(
        isolate: *mut Isolate,
        capacity: u32,
        manipulate_sequence: *mut __Cr_function_fn_b5f4b,
    ) {
        {
            let mut t_2 = rt::room!([u32; 1]);
            rt::temp!(t_1, vector_BigO);
            rt::temp!(t_3, __Cr_function_fn_b5f4b);
            vector_BigO::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<u32> {
                    __begin_: {
                        t_2 = [capacity];
                        &raw const t_2
                    } as *const u32,
                    __size_: 1,
                },
            );
            Self::test_swiss_hash_table_WithInitialCapacities_Isolate_ptr_vector_u32_ref_function_fn_ad24d(
                isolate,
                t_1.live(),
                {
                    *t_3.p() = __Cr_function_fn_b5f4b::__Cr_new_function_fn_ref_c6d61(manipulate_sequence);
                    t_3.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn test_swiss_hash_table_WithInitialCapacities_Isolate_ptr_vector_u32_ref_function_fn_ad24d(
        isolate: *mut Isolate,
        capacities: *const vector_BigO,
        manipulate_sequence: *mut __Cr_function_fn_b5f4b,
    ) {
        for capacity in rt::values(vector_BigO::begin_const(capacities).__i_, vector_BigO::end_const(capacities).__i_) {
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::local!(s, Self);
            Self::test_swiss_hash_table_ctor_Isolate_ptr_u32_2a8dc(s, isolate, capacity);
            let _s = rt::guard(s);
            __Cr_function_fn_b5f4b::__Cr_call_T_const_fdabb(manipulate_sequence, s);
        }
    }
}

/// Determines whether or not to run VerifyHeap after each operation. Can make
/// debugging easier.
pub const kVerifyAfterEachStep: bool = false;
