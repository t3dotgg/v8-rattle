// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-name-dictionary-infra.cc, test/unittests/objects/swiss-name-dictionary-infra.h

use crate::experimental::redline::fast::scope::New;
use crate::lib::functional::{NewCopy, __policy_func, __policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{OptionalStringBasicString, optional};
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{UnorderedMapCachedKey, eq};
use crate::lib::vector::{VectorPropertyDetails, VectorStringAllocator, VectorU32Allocator};
use crate::src::base::logging::{
    check, check_implies, cmp_eq_impl_6, cmp_eq_impl_i32_2, cmp_eq_impl_tagged_object_2, cmp_lt_impl_lhs, v8_fatal,
};
use crate::src::common::globals::AllocationType;
use crate::src::copies::base::logging::{cmp_eq_impl_internal_index, cmp_ne_impl_u32_2};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::name::{HashFieldType, Name, Symbol};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, NONE, PropertyCellType, PropertyConstness, PropertyDetails, PropertyKind, READ_ONLY,
    property_attributes_from_int,
};
use crate::src::objects::string::String;
use crate::src::objects::swiss_hash_table_helpers::{H2_BITS, h2};
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::TaggedStringUnion;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_smi_object;
use crate::test_::unittests::objects::swiss_name_dictionary_csa_unittest::{
    Add, CSATestRunner, CheckCounts, CheckEnumerationOrder, Delete, FindEntry, GetData, Put, RehashInplace, Shrink,
    VerifyHeap,
};
use crate::test_::unittests::objects::swiss_name_dictionary_unittest::RuntimeTestRunner;

pub static NO_VALUE: rt::Const<OptionalStringBasicString> = rt::Const::new(rt::zeroed());

pub static NO_DETAILS: rt::Const<optional<PropertyDetails>> = rt::Const::new(rt::zeroed());

pub static NO_UINT32: rt::Const<optional<u32>> = rt::Const::new(rt::zeroed());

pub static INDEX_UNKNOWN: rt::Const<optional<InternalIndex>> = rt::Const::new(rt::zeroed());

pub static INTERESTING_INITIAL_CAPACITIES: rt::Late<VectorU32Allocator> = rt::Late::zeroed();

pub unsafe fn start_interesting_initial_capacities() {
    VectorU32Allocator::construct_from_initializer_list(
        INTERESTING_INITIAL_CAPACITIES.start(),
        initializer_list::<u32> {
            __begin: &[
                4u32,
                8,
                16,
                128,
                (1i32 << (size_of::<u16>() * 8)) as u32,
                (1i32 << (size_of::<u16>() * 8 + 1)) as u32,
            ] as *const [u32; 6] as *const u32,
            __size: 6,
        },
    );
    rt::at_exit!(INTERESTING_INITIAL_CAPACITIES.start());
}

pub static CAPACITIES_FOR_SLOW_SANITIZER_TESTS: rt::Late<VectorU32Allocator> = rt::Late::zeroed();

pub unsafe fn start_capacities_for_slow_sanitizer_tests() {
    VectorU32Allocator::construct_copy(CAPACITIES_FOR_SLOW_SANITIZER_TESTS.start(), INTERESTING_INITIAL_CAPACITIES.p());
    rt::at_exit!(CAPACITIES_FOR_SLOW_SANITIZER_TESTS.start());
}

pub static CAPACITIES_FOR_SLOW_DEBUG_TESTS: rt::Late<VectorU32Allocator> = rt::Late::zeroed();

pub unsafe fn start_capacities_for_slow_debug_tests() {
    VectorU32Allocator::construct_copy(CAPACITIES_FOR_SLOW_DEBUG_TESTS.start(), INTERESTING_INITIAL_CAPACITIES.p());
    rt::at_exit!(CAPACITIES_FOR_SLOW_DEBUG_TESTS.start());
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
    pub unsafe fn eq(self, other: Self) -> bool { self.value == other.value }
}

/// Wrapping this in a struct makes the tests a bit more readable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeH2 {
    pub value: u8,
}

impl FakeH2 {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.value == other.value }
}

/// Representation of keys used when writing test cases.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Key {
    pub str_: basic_string<i8>,
    /// If present, contains the value we faked the key's H1 hash with.
    pub h1_override: optional<FakeH1>,
    /// If present, contains the value we faked the key's H2 hash with.
    pub h2_override: optional<FakeH2>,
}

impl Key {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).str_); }
}

impl rt::Destroy for Key {
    #[inline(always)]
    unsafe fn destroy(this: *mut Key) { Key::destroy(this) }
}

/// Internal representation of keys. See |create_key_with_hash| for details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachedKey {
    pub key_symbol: Handle<Symbol>,
    /// If present, contains the value we faked the key's H1 hash with.
    pub h1_override: optional<FakeH1>,
    /// If present, contains the value we faked the key's H2 hash with.
    pub h2_override: optional<FakeH2>,
}

impl CachedKey {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            key_symbol: Handle::<Symbol>::new(),
            h1_override: optional::<FakeH1>::new(),
            h2_override: optional::<FakeH2>::new(),
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).key_symbol = (*p1).key_symbol;
        (*this).h1_override = (*p1).h1_override;
        (*this).h2_override = (*p1).h2_override;
        this
    }
}

impl New for CachedKey {
    #[inline(always)]
    unsafe fn new() -> Self { CachedKey::new() }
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
    pub keys: UnorderedMapCachedKey,
    pub runner: TestRunner,
}

impl<TestRunner: Copy> TestSequence<TestRunner> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnorderedMapCachedKey::destroy_6(&raw mut (*this).keys); }

    #[inline]
    pub unsafe fn add(this: *mut Self, key: DirectHandle<Name>, value: DirectHandle<Object>, details: PropertyDetails)
    where
        TestRunner: Add + VerifyHeap,
    {
        <TestRunner as Add>::add(&raw mut (*this).runner, key, value, details);
        if VERIFY_AFTER_EACH_STEP {
            <TestRunner as VerifyHeap>::verify_heap(&raw mut (*this).runner);
        }
    }

    #[inline]
    pub unsafe fn add_key(
        this: *mut Self,
        key: *const Key,
        value: *mut OptionalStringBasicString,
        mut details: optional<PropertyDetails>,
    ) where
        TestRunner: Add + VerifyHeap,
    {
        if !OptionalStringBasicString::to_bool(value) {
            OptionalStringBasicString::assign_v_i8(value, rt::literal(b"dummy_value\0"));
        }
        if !details.to_bool() {
            optional::<PropertyDetails>::assign_v(&raw mut details, PropertyDetails::empty(PropertyCellType::NoCell));
        }
        let key_handle = create_key_with_hash((*this).isolate, &raw mut (*this).keys, key);
        let value_handle =
            DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                <basic_string<i8>>::c_str(OptionalStringBasicString::value_mut(value)),
                AllocationType::Young,
            ));
        Self::add(this, key_handle, value_handle, *optional::<PropertyDetails>::value_mut(&raw mut details));
    }

    #[inline]
    pub unsafe fn update_by_key(
        this: *mut Self,
        key: DirectHandle<Name>,
        new_value: DirectHandle<Object>,
        new_details: PropertyDetails,
    ) where
        TestRunner: FindEntry + Put + VerifyHeap,
    {
        let entry = <TestRunner as FindEntry>::find_entry(&raw mut (*this).runner, key);
        check!(entry.is_found(), c"entry.is_found()");
        <TestRunner as Put>::put(&raw mut (*this).runner, entry, new_value, new_details);
        if VERIFY_AFTER_EACH_STEP {
            <TestRunner as VerifyHeap>::verify_heap(&raw mut (*this).runner);
        }
    }

    #[inline]
    pub unsafe fn update_by_key_key(
        this: *mut Self,
        existing_key: *const Key,
        new_value: *mut basic_string<i8>,
        new_details: PropertyDetails,
    ) where
        TestRunner: FindEntry + Put + VerifyHeap,
    {
        let key_handle = create_key_with_hash((*this).isolate, &raw mut (*this).keys, existing_key);
        let value_handle =
            DirectHandle::<Object>::from_handle_string(FactoryBase::<Factory>::new_string_from_ascii_checked(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                <basic_string<i8>>::c_str(new_value),
                AllocationType::Young,
            ));
        Self::update_by_key(this, key_handle, value_handle, new_details);
    }

    #[inline]
    pub unsafe fn delete_by_key(this: *mut Self, key: DirectHandle<Name>)
    where
        TestRunner: FindEntry + Delete + VerifyHeap,
    {
        let entry = <TestRunner as FindEntry>::find_entry(&raw mut (*this).runner, key);
        check!(entry.is_found(), c"entry.is_found()");
        <TestRunner as Delete>::delete(&raw mut (*this).runner, entry);
        if VERIFY_AFTER_EACH_STEP {
            <TestRunner as VerifyHeap>::verify_heap(&raw mut (*this).runner);
        }
    }

    #[inline]
    pub unsafe fn delete_by_key_key(this: *mut Self, existing_key: *const Key)
    where
        TestRunner: FindEntry + Delete + VerifyHeap,
    {
        let key_handle = create_key_with_hash((*this).isolate, &raw mut (*this).keys, existing_key);
        Self::delete_by_key(this, key_handle);
    }

    #[inline]
    pub unsafe fn check_data_at_key(
        this: *mut Self,
        key: DirectHandle<Name>,
        mut expected_index_opt: optional<InternalIndex>,
        mut expected_value_opt: optional<Handle<Object>>,
        mut expected_details_opt: optional<PropertyDetails>,
    ) where
        TestRunner: FindEntry + GetData,
    {
        let actual_index = <TestRunner as FindEntry>::find_entry(&raw mut (*this).runner, key);
        if expected_index_opt.to_bool() {
            let _cmp = cmp_eq_impl_internal_index(
                *optional::<InternalIndex>::value_mut(&raw mut expected_index_opt),
                actual_index,
            );
            rt::check!(_cmp, v8_fatal, c"expected_index_opt.value() == actual_index");
        }
        if actual_index.is_found() {
            let data = <TestRunner as GetData>::get_data(&raw mut (*this).runner, actual_index);
            let _cmp = cmp_eq_impl_tagged_object_2::<Name>(
                key.deref(),
                <TaggedArrayBase<FixedArray, Object>>::get(
                    data.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    0,
                ),
            );
            rt::check!(_cmp, v8_fatal, c"*key == data->get(0)");
            if expected_value_opt.to_bool() {
                check!(
                    Object::strict_equals(
                        (*optional::<Handle<Object>>::value_mut(&raw mut expected_value_opt)).deref_object(),
                        <TaggedArrayBase<FixedArray, Object>>::get(
                            data.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            1
                        )
                    ),
                    c"Object::StrictEquals(*expected_value_opt.value(), data->get(1))"
                );
            }
            if expected_details_opt.to_bool() {
                let _cmp = cmp_eq_impl_smi_object(
                    (*optional::<PropertyDetails>::value_mut(&raw mut expected_details_opt)).as_smi(),
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        data.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        2,
                    ),
                );
                rt::check!(_cmp, v8_fatal, c"expected_details_opt.value().AsSmi() == data->get(2)");
            }
        }
    }

    #[inline]
    pub unsafe fn check_data_at_key_key(
        this: *mut Self,
        expected_key: *const Key,
        expected_index: optional<InternalIndex>,
        expected_value: *mut OptionalStringBasicString,
        expected_details: optional<PropertyDetails>,
    ) where
        TestRunner: FindEntry + GetData,
    {
        let key_handle = create_key_with_hash((*this).isolate, &raw mut (*this).keys, expected_key);
        let mut value_handle_opt = optional::<Handle<Object>>::new();
        if OptionalStringBasicString::to_bool(expected_value) {
            optional::<Handle<Object>>::assign_v_move::<Handle<String>>(
                &raw mut value_handle_opt,
                FactoryBase::<Factory>::new_string_from_ascii_checked(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                    <basic_string<i8>>::c_str(OptionalStringBasicString::value_mut(expected_value)),
                    AllocationType::Young,
                ),
            );
        }
        Self::check_data_at_key(this, key_handle, expected_index, value_handle_opt, expected_details);
    }

    #[inline]
    pub unsafe fn check_key_absent(this: *mut Self, key: DirectHandle<Name>)
    where
        TestRunner: FindEntry,
    {
        check!(
            <TestRunner as FindEntry>::find_entry(&raw mut (*this).runner, key).is_not_found(),
            c"runner_.FindEntry(key).is_not_found()"
        );
    }

    #[inline]
    pub unsafe fn check_key_absent_key(this: *mut Self, expected_key: *const Key)
    where
        TestRunner: FindEntry,
    {
        let key_handle = create_key_with_hash((*this).isolate, &raw mut (*this).keys, expected_key);
        Self::check_key_absent(this, key_handle);
    }

    #[inline]
    pub unsafe fn check_has_key(this: *mut Self, expected_key: *const Key)
    where
        TestRunner: FindEntry,
    {
        let key_handle = create_key_with_hash((*this).isolate, &raw mut (*this).keys, expected_key);
        check!(
            <TestRunner as FindEntry>::find_entry(&raw mut (*this).runner, key_handle).is_found(),
            c"runner_.FindEntry(key_handle).is_found()"
        );
    }

    #[inline]
    pub unsafe fn check_counts(
        this: *mut Self,
        capacity: optional<u32>,
        elements: optional<u32>,
        deleted: optional<u32>,
    ) where
        TestRunner: CheckCounts,
    {
        <TestRunner as CheckCounts>::check_counts(&raw mut (*this).runner, capacity, elements, deleted);
    }

    #[inline]
    pub unsafe fn check_enumeration_order(this: *mut Self, keys: *const VectorStringAllocator)
    where
        TestRunner: CheckEnumerationOrder,
    {
        <TestRunner as CheckEnumerationOrder>::check_enumeration_order(&raw mut (*this).runner, keys);
    }

    #[inline]
    pub unsafe fn rehash_inplace(this: *mut Self)
    where
        TestRunner: RehashInplace,
    {
        <TestRunner as RehashInplace>::rehash_inplace(&raw mut (*this).runner);
    }

    #[inline]
    pub unsafe fn shrink(this: *mut Self)
    where
        TestRunner: Shrink,
    {
        <TestRunner as Shrink>::shrink(&raw mut (*this).runner);
    }

    #[inline]
    pub unsafe fn is_runtime_test<const N: bool>() -> bool { N }

    #[inline]
    pub unsafe fn verify_heap(this: *mut Self)
    where
        TestRunner: VerifyHeap,
    {
        <TestRunner as VerifyHeap>::verify_heap(&raw mut (*this).runner);
    }

    #[inline]
    pub unsafe fn boundary_indices(ret: *mut VectorU32Allocator, capacity: u32) {
        if capacity == 4 && SwissNameDictionary::max_usable_capacity(4) < 4 {
            // If we cannot put 4 entries in a capacity 4 table without resizing, just
            // work with 3 boundary indices.
            VectorU32Allocator::construct_from_initializer_list(
                ret,
                initializer_list::<u32> {
                    __begin: &[0u32, capacity - 2, capacity - 1] as *const [u32; 3] as *const u32,
                    __size: 3,
                },
            );
            return;
        }
        VectorU32Allocator::construct_from_initializer_list(
            ret,
            initializer_list::<u32> {
                __begin: &[0u32, 1, capacity.wrapping_sub(2), capacity.wrapping_sub(1)] as *const [u32; 4]
                    as *const u32,
                __size: 4,
            },
        );
    }

    #[inline]
    pub unsafe fn with_all_interesting_initial_capacities(
        isolate: *mut Isolate,
        manipulate_sequence: *mut function<*const __policy_storage, *mut Self>,
    ) where
        function<*const __policy_storage, *mut Self>: rt::Destroy,
        Self: Construct,
        __policy_func<unsafe fn(*const __policy_storage, *mut Self)>: NewCopy,
    {
        Self::with_initial_capacities(
            isolate,
            INTERESTING_INITIAL_CAPACITIES.p(),
            &mut rt::scoped(function::<*const __policy_storage, *mut TestSequence<TestRunner>>::new_copy(
                manipulate_sequence,
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn with_initial_capacity(
        isolate: *mut Isolate,
        capacity: u32,
        manipulate_sequence: *mut function<*const __policy_storage, *mut Self>,
    ) where
        function<*const __policy_storage, *mut Self>: rt::Destroy,
        Self: Construct,
        __policy_func<unsafe fn(*const __policy_storage, *mut Self)>: NewCopy,
    {
        {
            let mut t = rt::room!([u32; 1]);
            rt::temp!(t_2, VectorU32Allocator);
            rt::temp!(t_3, function<*const __policy_storage, *mut Self>);
            VectorU32Allocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<u32> {
                    __begin: {
                        t = [capacity];
                        &raw const t
                    } as *const u32,
                    __size: 1,
                },
            );
            Self::with_initial_capacities(isolate, t_2.live(), {
                *t_3.p() =
                    function::<*const __policy_storage, *mut TestSequence<TestRunner>>::new_copy(manipulate_sequence);
                t_3.live()
            });
        }
    }

    /// For each capacity in |capacities|, create a TestSequence and run the given
    /// function on it.
    #[inline]
    pub unsafe fn with_initial_capacities(
        isolate: *mut Isolate,
        capacities: *const VectorU32Allocator,
        manipulate_sequence: *mut function<*const __policy_storage, *mut Self>,
    ) where
        Self: Construct,
    {
        for capacity in
            rt::values(VectorU32Allocator::begin_const(capacities).__i, VectorU32Allocator::end_const(capacities).__i)
        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::object!(Self, s = <Self as Construct>::construct(isolate, capacity));
            function::<*const __policy_storage, *mut TestSequence<TestRunner>>::call_3(manipulate_sequence, s);
        }
    }
}

impl TestSequence<CSATestRunner> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, initial_capacity: u32) {
        (*this).isolate = isolate;
        (*this).initial_capacity = initial_capacity;
        (*this).keys = UnorderedMapCachedKey::new();
        CSATestRunner::construct(&raw mut (*this).runner, isolate, initial_capacity, &raw mut (*this).keys);
    }
}

impl TestSequence<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, initial_capacity: u32) {
        (*this).isolate = isolate;
        (*this).initial_capacity = initial_capacity;
        (*this).keys = UnorderedMapCachedKey::new();
        (*this).runner = RuntimeTestRunner::new(isolate, initial_capacity, &raw mut (*this).keys);
    }
}

/// Determines whether or not to run VerifyHeap after each operation. Can make
/// debugging easier.
pub const VERIFY_AFTER_EACH_STEP: bool = false;

impl<TestRunner: Copy> rt::Destroy for TestSequence<TestRunner> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestSequence<TestRunner>) { TestSequence::<TestRunner>::destroy(this) }
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate, initial_capacity: u32);
}

impl Construct for TestSequence<CSATestRunner> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate, initial_capacity: u32) {
        TestSequence::<CSATestRunner>::construct(this, isolate, initial_capacity)
    }
}

impl Construct for TestSequence<RuntimeTestRunner> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate, initial_capacity: u32) {
        TestSequence::<RuntimeTestRunner>::construct(this, isolate, initial_capacity)
    }
}

pub unsafe fn make_distinct_details(ret: *mut VectorPropertyDetails) {
    VectorPropertyDetails::construct_with_x(ret, 32, &PropertyDetails::empty(PropertyCellType::NoCell));
    let _result = rt::guard(ret);
    let mut i: i32 = 0;
    {
        let mut t = rt::room!([PropertyKind; 2]);
        *(&raw mut t as *mut PropertyKind) = PropertyKind::Accessor;
        *(&raw mut t as *mut PropertyKind).add(1) = PropertyKind::Accessor;
        let range = initializer_list::<PropertyKind> { __begin: &raw mut t as *const PropertyKind, __size: 2 };
        for kind in rt::values(range.begin(), range.end()) {
            {
                let mut t_2 = rt::room!([PropertyConstness; 2]);
                *(&raw mut t_2 as *mut PropertyConstness) = PropertyConstness::Const;
                *(&raw mut t_2 as *mut PropertyConstness).add(1) = PropertyConstness::Mutable;
                let range_2 = initializer_list::<PropertyConstness> {
                    __begin: &raw mut t_2 as *const PropertyConstness,
                    __size: 2,
                };
                for constness in rt::values(range_2.begin(), range_2.end()) {
                    {
                        let mut t_3 = rt::room!([bool; 2]);
                        *(&raw mut t_3 as *mut bool) = true;
                        *(&raw mut t_3 as *mut bool).add(1) = false;
                        let range_3 = initializer_list::<bool> { __begin: &raw mut t_3 as *const bool, __size: 2 };
                        for writeable in rt::values(range_3.begin(), range_3.end()) {
                            {
                                let mut t_4 = rt::room!([bool; 2]);
                                *(&raw mut t_4 as *mut bool) = true;
                                *(&raw mut t_4 as *mut bool).add(1) = false;
                                let range_4 =
                                    initializer_list::<bool> { __begin: &raw mut t_4 as *const bool, __size: 2 };
                                for enumerable in rt::values(range_4.begin(), range_4.end()) {
                                    {
                                        let mut t_5 = rt::room!([bool; 2]);
                                        *(&raw mut t_5 as *mut bool) = true;
                                        *(&raw mut t_5 as *mut bool).add(1) = false;
                                        let range_5 = initializer_list::<bool> {
                                            __begin: &raw mut t_5 as *const bool,
                                            __size: 2,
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
                                            let attributes = property_attributes_from_int(attrs as i32);
                                            let mut details = PropertyDetails::with_kind(
                                                kind,
                                                attributes,
                                                PropertyCellType::NoCell,
                                                0,
                                            );
                                            details = details.copy_with_constness(constness);
                                            *VectorPropertyDetails::index(ret, i as usize) = details;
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
pub unsafe fn create_key_with_hash(
    isolate: *mut Isolate,
    keys: *mut UnorderedMapCachedKey,
    key: *const Key,
) -> DirectHandle<Name> {
    let iter = UnorderedMapCachedKey::find(keys, &raw const (*key).str_);
    let key_symbol: Handle<Symbol>;
    if eq::<basic_string<i8>, CachedKey>(iter, UnorderedMapCachedKey::end(keys)) {
        // We haven't seen the given string as a key in the current
        // TestSequence. Create it, fake its hash if requested and cache it.

        key_symbol = Factory::new_symbol(Isolate::factory(isolate), AllocationType::Old);
        // We use the description field to store the original string key for
        // debugging.
        let description = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            <basic_string<i8>>::c_str(&raw const (*key).str_),
            AllocationType::Young,
        ));
        Symbol::set_description(
            key_symbol.arrow().arrow(),
            TaggedStringUnion::from_tagged::<String>(description.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let new_info = CachedKey { key_symbol, h1_override: (*key).h1_override, h2_override: (*key).h2_override };
        CachedKey::assign(UnorderedMapCachedKey::index(keys, &raw const (*key).str_), &raw const new_info);
        if (*key).h1_override.to_bool() || (*key).h2_override.to_bool() {
            let actual_hash = Name::hash(key_symbol.arrow().arrow() as *const Name);
            let mut fake_hash = actual_hash as i32;
            if (*key).h1_override.to_bool() {
                let override_with = (*optional::<FakeH1>::value(&raw const (*key).h1_override)).value;
                // We cannot override h1 with 0 unless we also override h2 with a
                // non-zero value. Otherwise, the overall hash may become 0 (which is
                // forbidden) based on the (nondeterministic) choice of h2.
                check_implies!(
                    override_with == 0,
                    (*key).h2_override.to_bool()
                        && (*optional::<FakeH2>::value(&raw const (*key).h2_override)).value != 0,
                    c"override_with == 0 implies key.h2_override && key.h2_override.value().value != 0"
                );
                fake_hash = ((override_with << H2_BITS) | h2(actual_hash) as u32) as i32;
            }
            if (*key).h2_override.to_bool() {
                // Unset  7 bits belonging to H2:
                fake_hash &= !((1 << H2_BITS) - 1);
                let override_with = (*optional::<FakeH2>::value(&raw const (*key).h2_override)).value;
                // Same as above, but for h2: Prevent accidentally creating 0 fake hash.
                check_implies!(
                    override_with == 0,
                    (*key).h1_override.to_bool()
                        && (*optional::<FakeH1>::value(&raw const (*key).h1_override)).value != 0,
                    c"override_with == 0 implies key.h1_override && key.h1_override.value().value != 0"
                );
                let _cmp = cmp_lt_impl_lhs::<u8>(
                    (*optional::<FakeH2>::value(&raw const (*key).h2_override)).value,
                    1 << H2_BITS,
                );
                rt::check!(_cmp, v8_fatal, c"key.h2_override.value().value < 1 << swiss_table::kH2Bits");
                fake_hash |= h2(override_with as u32) as i32;
            }
            // Prepare what to put into the hash field.
            let hash_field = Name::create_hash_field_value(fake_hash as u32, HashFieldType::Hash);
            let _cmp = cmp_ne_impl_u32_2(hash_field, 0);
            rt::check!(_cmp, v8_fatal, c"hash_field != 0");
            Name::set_raw_hash_field(key_symbol.arrow().arrow() as *mut Name, hash_field);
            let _cmp = cmp_eq_impl_i32_2(fake_hash, Name::hash(key_symbol.arrow().arrow() as *const Name));
            rt::check!(_cmp, v8_fatal, c"fake_hash == key_symbol->hash()");
        }
        DirectHandle::<Name>::from_handle_symbol(key_symbol)
    } else {
        // We've seen this key before. Return the cached version.
        let cached_info = &raw mut (*iter.arrow()).second;
        // Internal consistency check: Make sure that we didn't request something
        // else w.r.t. hash faking when using this key before. If so, the test case
        // would make inconsistent assumptions about how the hashes should be faked
        // and be broken.
        let _cmp = cmp_eq_impl_6::<FakeH1, optional<FakeH1>>(
            &raw const (*cached_info).h1_override,
            &raw const (*key).h1_override,
        );
        rt::check!(_cmp, v8_fatal, c"cached_info.h1_override == key.h1_override");
        let _cmp = cmp_eq_impl_6::<FakeH2, optional<FakeH2>>(
            &raw const (*cached_info).h2_override,
            &raw const (*key).h2_override,
        );
        rt::check!(_cmp, v8_fatal, c"cached_info.h2_override == key.h2_override");
        DirectHandle::<Name>::from_handle_symbol((*cached_info).key_symbol)
    }
}

pub static DISTINCT_PROPERTY_DETAILS: rt::Late<VectorPropertyDetails> = rt::Late::zeroed();

pub unsafe fn start_distinct_property_details() {
    make_distinct_details(DISTINCT_PROPERTY_DETAILS.start());
    rt::at_exit!(DISTINCT_PROPERTY_DETAILS.start());
}
