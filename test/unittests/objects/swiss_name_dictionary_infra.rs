// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-name-dictionary-infra.cc, test/unittests/objects/swiss-name-dictionary-infra.h

use crate::include::v8_maybe::New;
use crate::lib::functional::{NewCopy, __policy_func, __policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::optional::{FakeH1Opt, FakeH2Opt, OptionalStringBasicString, optional_2, optional_3};
use crate::lib::string::string;
use crate::lib::unordered_map::{KeyCache, eq};
use crate::lib::vector::vector;
use crate::src::base::logging::{
    check, check_eq_4, check_implies, cmp_eq_impl_4, cmp_eq_impl_tagged_object, cmp_lt_impl, v8_fatal,
};
use crate::src::common::globals::AllocationType;
use crate::src::copies::base::logging::{cmp_eq_impl_lhs_internal_index, cmp_ne_impl_u32};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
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
use crate::src::objects::tagged::TaggedUnion;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_smi_object;
use crate::test_::unittests::objects::swiss_name_dictionary_csa_unittest::CSATestRunner;
use crate::test_::unittests::objects::swiss_name_dictionary_shared_tests::{
    CheckCounts, CheckEnumerationOrder, CheckHasKey, RehashInplace, Shrink, VerifyHeap,
};
use crate::test_::unittests::objects::swiss_name_dictionary_unittest::RuntimeTestRunner;
use rt::{Place as _, Ptr, Text as _};

pub static NO_VALUE: rt::Const<OptionalStringBasicString> = rt::Const::new(rt::zeroed());

pub static NO_DETAILS: rt::Const<optional_3<PropertyDetails>> = rt::Const::new(rt::zeroed());

pub static NO_UINT32: rt::Const<optional_2<u32>> = rt::Const::new(rt::zeroed());

pub static INDEX_UNKNOWN: rt::Const<optional_3<InternalIndex>> = rt::Const::new(rt::zeroed());

pub static INTERESTING_INITIAL_CAPACITIES: rt::Late<vector<u32, allocator<u32>>> = rt::Late::zeroed();

pub unsafe fn start_interesting_initial_capacities() {
    *INTERESTING_INITIAL_CAPACITIES.start().m() = vector::from_initializer_list(initializer_list::of(&[
        4,
        8,
        16,
        128,
        (1i32 << (size_of::<u16>() * 8)) as u32,
        (1i32 << (size_of::<u16>() * 8 + 1)) as u32,
    ]));
    rt::at_exit!(INTERESTING_INITIAL_CAPACITIES.start());
}

pub static CAPACITIES_FOR_SLOW_SANITIZER_TESTS: rt::Late<vector<u32, allocator<u32>>> = rt::Late::zeroed();

pub unsafe fn start_capacities_for_slow_sanitizer_tests() {
    *CAPACITIES_FOR_SLOW_SANITIZER_TESTS.start().m() =
        vector::<u32, allocator<u32>>::new_copy(INTERESTING_INITIAL_CAPACITIES.p());
    rt::at_exit!(CAPACITIES_FOR_SLOW_SANITIZER_TESTS.start());
}

pub static CAPACITIES_FOR_SLOW_DEBUG_TESTS: rt::Late<vector<u32, allocator<u32>>> = rt::Late::zeroed();

pub unsafe fn start_capacities_for_slow_debug_tests() {
    *CAPACITIES_FOR_SLOW_DEBUG_TESTS.start().m() =
        vector::<u32, allocator<u32>>::new_copy(INTERESTING_INITIAL_CAPACITIES.p());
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
    pub str_: string,
    /// If present, contains the value we faked the key's H1 hash with.
    pub h1_override: FakeH1Opt,
    /// If present, contains the value we faked the key's H2 hash with.
    pub h2_override: FakeH2Opt,
}

impl Key {
    #[inline]
    pub unsafe fn destroy(&self) { self.str_.destroy(); }
}

impl rt::Destroy for Key {
    #[inline(always)]
    unsafe fn destroy(this: *mut Key) { Key::destroy(&*this) }
}

/// Internal representation of keys. See |create_key_with_hash| for details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachedKey {
    pub key_symbol: Handle_2<Symbol>,
    /// If present, contains the value we faked the key's H1 hash with.
    pub h1_override: FakeH1Opt,
    /// If present, contains the value we faked the key's H2 hash with.
    pub h2_override: FakeH2Opt,
}

impl CachedKey {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { key_symbol: Handle_2::new(), h1_override: FakeH1Opt::new(), h2_override: FakeH2Opt::new() }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().key_symbol = other.key_symbol;
        self.m().h1_override = other.h1_override;
        self.m().h2_override = other.h2_override;
        self.p()
    }
}

rt::forward!(CachedKey as New: new() -> Self = Self::new);

/// Abstraction over executing a sequence of operations on a single hash table.
/// Actually performing those operations is done by the TestRunner.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSequence<TestRunner> {
    pub isolate: Ptr<Isolate>,
    pub initial_capacity: u32,
    /// Caches keys used in this TestSequence. See |create_key_with_hash| for
    /// details.
    pub keys: KeyCache,
    pub runner: TestRunner,
}

impl<TestRunner: Copy> TestSequence<TestRunner> {
    #[inline]
    pub unsafe fn destroy(&self) { self.keys.destroy(); }

    #[inline]
    pub unsafe fn add_key(
        &self,
        key: Ptr<Key>,
        value: Ptr<OptionalStringBasicString>,
        details: optional_3<PropertyDetails>,
    ) where
        Self: Add,
    {
        if !value.to_bool() {
            value.assign_value(Ptr::new(rt::literal(b"dummy_value\0")));
        }
        if !details.to_bool() {
            details.assign_value(PropertyDetails::empty(PropertyCellType::NO_CELL));
        }
        let key_handle = create_key_with_hash(self.isolate, self.keys.p(), key);
        let value_handle = DirectHandle::<Object, Handle<Object>>::from_handle_string(
            self.isolate.factory().new_string_from_ascii_checked(value.value_mut().c_str(), AllocationType::Young),
        );
        <Self as Add>::add(self, key_handle, value_handle, *details.value_mut());
    }

    #[inline]
    pub unsafe fn update_by_key_key(&self, existing_key: Ptr<Key>, new_value: Ptr<string>, new_details: PropertyDetails)
    where
        Self: UpdateByKey,
    {
        let key_handle = create_key_with_hash(self.isolate, self.keys.p(), existing_key);
        let value_handle = DirectHandle::<Object, Handle<Object>>::from_handle_string(
            self.isolate.factory().new_string_from_ascii_checked(new_value.c_str(), AllocationType::Young),
        );
        <Self as UpdateByKey>::update_by_key(self, key_handle, value_handle, new_details);
    }

    #[inline]
    pub unsafe fn delete_by_key_key(&self, existing_key: Ptr<Key>)
    where
        Self: DeleteByKey,
    {
        let key_handle = create_key_with_hash(self.isolate, self.keys.p(), existing_key);
        <Self as DeleteByKey>::delete_by_key(self, key_handle);
    }

    #[inline]
    pub unsafe fn check_data_at_key_key(
        &self,
        expected_key: Ptr<Key>,
        expected_index: optional_3<InternalIndex>,
        expected_value: Ptr<OptionalStringBasicString>,
        expected_details: optional_3<PropertyDetails>,
    ) where
        Self: CheckDataAtKey,
    {
        let key_handle = create_key_with_hash(self.isolate, self.keys.p(), expected_key);
        let value_handle_opt = optional_3::<Handle<Object>>::new();
        if expected_value.to_bool() {
            value_handle_opt.assign_value_move(
                self.isolate
                    .factory()
                    .new_string_from_ascii_checked(expected_value.value_mut().c_str(), AllocationType::Young),
            );
        }
        <Self as CheckDataAtKey>::check_data_at_key(
            self,
            key_handle,
            expected_index,
            value_handle_opt,
            expected_details,
        );
    }

    #[inline]
    pub unsafe fn check_key_absent_key(&self, expected_key: Ptr<Key>)
    where
        Self: CheckKeyAbsent,
    {
        let key_handle = create_key_with_hash(self.isolate, self.keys.p(), expected_key);
        <Self as CheckKeyAbsent>::check_key_absent(self, key_handle);
    }

    #[inline]
    pub unsafe fn is_runtime_test<const N: bool>() -> bool { N }

    #[inline]
    pub unsafe fn boundary_indices(ret: Ptr<vector<u32, allocator<u32>>>, capacity: u32) {
        if capacity == 4 && SwissNameDictionary::max_usable_capacity(4) < 4 {
            // If we cannot put 4 entries in a capacity 4 table without resizing, just
            // work with 3 boundary indices.
            *ret.m() = vector::from_initializer_list(initializer_list::of(&[0, capacity - 2, capacity - 1]));
            return;
        }
        *ret.m() = vector::from_initializer_list(initializer_list::of(&[
            0,
            1,
            capacity.wrapping_sub(2),
            capacity.wrapping_sub(1),
        ]));
    }

    #[inline]
    pub unsafe fn with_all_interesting_initial_capacities(
        isolate: Ptr<Isolate>,
        manipulate_sequence: Ptr<function<*const __policy_storage, *mut Self>>,
    ) where
        function<*const __policy_storage, *mut Self>: rt::Destroy,
        Self: Construct,
        __policy_func<unsafe fn(*const __policy_storage, *mut Self)>: NewCopy,
    {
        Self::with_initial_capacities(
            isolate,
            INTERESTING_INITIAL_CAPACITIES.p(),
            Ptr::to(
                &mut rt::scoped(function::<*const __policy_storage, *mut TestSequence<TestRunner>>::new_copy(
                    manipulate_sequence,
                ))
                .0,
            ),
        );
    }

    #[inline]
    pub unsafe fn with_initial_capacity(
        isolate: Ptr<Isolate>,
        capacity: u32,
        manipulate_sequence: Ptr<function<*const __policy_storage, *mut Self>>,
    ) where
        function<*const __policy_storage, *mut Self>: rt::Destroy,
        Self: Construct,
        __policy_func<unsafe fn(*const __policy_storage, *mut Self)>: NewCopy,
    {
        Self::with_initial_capacities(
            isolate,
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[capacity]))).0),
            Ptr::to(
                &mut rt::scoped(function::<*const __policy_storage, *mut TestSequence<TestRunner>>::new_copy(
                    manipulate_sequence,
                ))
                .0,
            ),
        );
    }

    /// For each capacity in |capacities|, create a TestSequence and run the given
    /// function on it.
    #[inline]
    pub unsafe fn with_initial_capacities(
        isolate: Ptr<Isolate>,
        capacities: Ptr<vector<u32, allocator<u32>>>,
        manipulate_sequence: Ptr<function<*const __policy_storage, *mut Self>>,
    ) where
        Self: Construct,
    {
        for capacity in rt::values(capacities.begin().__i, capacities.end().__i) {
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::object!(Self, s = <Self as Construct>::construct(isolate, capacity));
            manipulate_sequence.call(s);
        }
    }
}

impl TestSequence<CSATestRunner> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, initial_capacity: u32) {
        self.m().isolate = isolate;
        self.m().initial_capacity = initial_capacity;
        self.m().keys = KeyCache::new();
        self.runner.construct(isolate, initial_capacity, self.keys.p());
    }

    #[inline]
    pub unsafe fn add(
        &self,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
    ) {
        self.runner.add(key, value, details);
        if VERIFY_AFTER_EACH_STEP {
            self.runner.verify_heap();
        }
    }

    #[inline]
    pub unsafe fn update_by_key(
        &self,
        key: DirectHandle<Name>,
        new_value: DirectHandle<Object, Handle<Object>>,
        new_details: PropertyDetails,
    ) {
        let entry = self.runner.find_entry(key);
        check!(entry.is_found(), c"entry.is_found()");
        self.runner.put(entry, new_value, new_details);
        if VERIFY_AFTER_EACH_STEP {
            self.runner.verify_heap();
        }
    }

    #[inline]
    pub unsafe fn delete_by_key(&self, key: DirectHandle<Name>) {
        let entry = self.runner.find_entry(key);
        check!(entry.is_found(), c"entry.is_found()");
        self.runner.delete(entry);
        if VERIFY_AFTER_EACH_STEP {
            self.runner.verify_heap();
        }
    }

    #[inline]
    pub unsafe fn check_data_at_key(
        &self,
        key: DirectHandle<Name>,
        expected_index_opt: optional_3<InternalIndex>,
        expected_value_opt: optional_3<Handle<Object>>,
        expected_details_opt: optional_3<PropertyDetails>,
    ) {
        let actual_index = self.runner.find_entry(key);
        if expected_index_opt.to_bool() {
            let _cmp = cmp_eq_impl_lhs_internal_index(*expected_index_opt.value_mut(), actual_index);
            rt::check!(_cmp, v8_fatal, c"expected_index_opt.value() == actual_index");
        }
        if actual_index.is_found() {
            let data = self.runner.get_data(actual_index);
            let _cmp = cmp_eq_impl_tagged_object(key.deref(), data.get(0));
            rt::check!(_cmp, v8_fatal, c"*key == data->get(0)");
            if expected_value_opt.to_bool() {
                check!(
                    Object::strict_equals((*expected_value_opt.value_mut()).deref_object(), data.get(1)),
                    c"Object::StrictEquals(*expected_value_opt.value(), data->get(1))"
                );
            }
            if expected_details_opt.to_bool() {
                let _cmp = cmp_eq_impl_smi_object(expected_details_opt.value_mut().as_smi(), data.get(2));
                rt::check!(_cmp, v8_fatal, c"expected_details_opt.value().AsSmi() == data->get(2)");
            }
        }
    }

    #[inline]
    pub unsafe fn check_key_absent(&self, key: DirectHandle<Name>) {
        check!(self.runner.find_entry(key).is_not_found(), c"runner_.FindEntry(key).is_not_found()");
    }

    #[inline]
    pub unsafe fn check_has_key(&self, expected_key: Ptr<Key>) {
        let key_handle = create_key_with_hash(self.isolate, self.keys.p(), expected_key);
        check!(self.runner.find_entry(key_handle).is_found(), c"runner_.FindEntry(key_handle).is_found()");
    }

    #[inline]
    pub unsafe fn check_counts(&self, capacity: optional_2<u32>, elements: optional_2<u32>, deleted: optional_2<u32>) {
        self.runner.check_counts(capacity, elements, deleted);
    }

    #[inline]
    pub unsafe fn check_enumeration_order(&self, keys: Ptr<vector<string, allocator<string>>>) {
        self.runner.check_enumeration_order(keys);
    }

    #[inline]
    pub unsafe fn rehash_inplace(&self) { self.runner.rehash_inplace(); }

    #[inline]
    pub unsafe fn shrink(&self) { self.runner.shrink(); }

    #[inline]
    pub unsafe fn verify_heap(&self) { self.runner.verify_heap(); }
}

impl TestSequence<RuntimeTestRunner> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, initial_capacity: u32) {
        self.m().isolate = isolate;
        self.m().initial_capacity = initial_capacity;
        self.m().keys = KeyCache::new();
        self.m().runner = RuntimeTestRunner::new(isolate, initial_capacity, self.keys.p());
    }

    #[inline]
    pub unsafe fn add(
        &self,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
    ) {
        self.runner.add(key, value, details);
        if VERIFY_AFTER_EACH_STEP {
            self.runner.verify_heap();
        }
    }

    #[inline]
    pub unsafe fn update_by_key(
        &self,
        key: DirectHandle<Name>,
        new_value: DirectHandle<Object, Handle<Object>>,
        new_details: PropertyDetails,
    ) {
        let entry = self.runner.find_entry(key);
        check!(entry.is_found(), c"entry.is_found()");
        self.runner.put(entry, new_value, new_details);
        if VERIFY_AFTER_EACH_STEP {
            self.runner.verify_heap();
        }
    }

    #[inline]
    pub unsafe fn delete_by_key(&self, key: DirectHandle<Name>) {
        let entry = self.runner.find_entry(key);
        check!(entry.is_found(), c"entry.is_found()");
        self.runner.delete(entry);
        if VERIFY_AFTER_EACH_STEP {
            self.runner.verify_heap();
        }
    }

    #[inline]
    pub unsafe fn check_data_at_key(
        &self,
        key: DirectHandle<Name>,
        expected_index_opt: optional_3<InternalIndex>,
        expected_value_opt: optional_3<Handle<Object>>,
        expected_details_opt: optional_3<PropertyDetails>,
    ) {
        let actual_index = self.runner.find_entry(key);
        if expected_index_opt.to_bool() {
            let _cmp = cmp_eq_impl_lhs_internal_index(*expected_index_opt.value_mut(), actual_index);
            rt::check!(_cmp, v8_fatal, c"expected_index_opt.value() == actual_index");
        }
        if actual_index.is_found() {
            let data = self.runner.get_data(actual_index);
            let _cmp = cmp_eq_impl_tagged_object(key.deref(), data.get(0));
            rt::check!(_cmp, v8_fatal, c"*key == data->get(0)");
            if expected_value_opt.to_bool() {
                check!(
                    Object::strict_equals((*expected_value_opt.value_mut()).deref_object(), data.get(1)),
                    c"Object::StrictEquals(*expected_value_opt.value(), data->get(1))"
                );
            }
            if expected_details_opt.to_bool() {
                let _cmp = cmp_eq_impl_smi_object(expected_details_opt.value_mut().as_smi(), data.get(2));
                rt::check!(_cmp, v8_fatal, c"expected_details_opt.value().AsSmi() == data->get(2)");
            }
        }
    }

    #[inline]
    pub unsafe fn check_key_absent(&self, key: DirectHandle<Name>) {
        check!(self.runner.find_entry(key).is_not_found(), c"runner_.FindEntry(key).is_not_found()");
    }

    #[inline]
    pub unsafe fn check_has_key(&self, expected_key: Ptr<Key>) {
        let key_handle = create_key_with_hash(self.isolate, self.keys.p(), expected_key);
        check!(self.runner.find_entry(key_handle).is_found(), c"runner_.FindEntry(key_handle).is_found()");
    }

    #[inline]
    pub unsafe fn check_counts(&self, capacity: optional_2<u32>, elements: optional_2<u32>, deleted: optional_2<u32>) {
        self.runner.check_counts(capacity, elements, deleted);
    }

    #[inline]
    pub unsafe fn check_enumeration_order(&self, keys: Ptr<vector<string, allocator<string>>>) {
        self.runner.check_enumeration_order(keys);
    }

    #[inline]
    pub unsafe fn rehash_inplace(&self) { self.runner.rehash_inplace(); }

    #[inline]
    pub unsafe fn shrink(&self) { self.runner.shrink(); }

    #[inline]
    pub unsafe fn verify_heap(&self) { self.runner.verify_heap(); }
}

/// Determines whether or not to run VerifyHeap after each operation. Can make
/// debugging easier.
pub const VERIFY_AFTER_EACH_STEP: bool = false;

impl<TestRunner: Copy> rt::Destroy for TestSequence<TestRunner> {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestSequence<TestRunner>) { TestSequence::<TestRunner>::destroy(&*this) }
}

rt::forward!(TestSequence<CSATestRunner> as Construct: construct(&self, isolate: Ptr<Isolate>, initial_capacity: u32) = Self::construct);
rt::forward!(TestSequence<RuntimeTestRunner> as Construct: construct(&self, isolate: Ptr<Isolate>, initial_capacity: u32) = Self::construct);
rt::forward!(TestSequence<CSATestRunner> as Add: add(&self, key: DirectHandle<Name>, value: DirectHandle<Object, Handle<Object>>, details: PropertyDetails) = Self::add);
rt::forward!(TestSequence<RuntimeTestRunner> as Add: add(&self, key: DirectHandle<Name>, value: DirectHandle<Object, Handle<Object>>, details: PropertyDetails) = Self::add);

pub trait Add: Sized {
    unsafe fn add(
        &self,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
    );
}

rt::forward!(TestSequence<CSATestRunner> as UpdateByKey: update_by_key(&self, key: DirectHandle<Name>, new_value: DirectHandle<Object, Handle<Object>>, new_details: PropertyDetails) = Self::update_by_key);
rt::forward!(TestSequence<RuntimeTestRunner> as UpdateByKey: update_by_key(&self, key: DirectHandle<Name>, new_value: DirectHandle<Object, Handle<Object>>, new_details: PropertyDetails) = Self::update_by_key);

pub trait UpdateByKey: Sized {
    unsafe fn update_by_key(
        &self,
        key: DirectHandle<Name>,
        new_value: DirectHandle<Object, Handle<Object>>,
        new_details: PropertyDetails,
    );
}

rt::forward!(TestSequence<CSATestRunner> as DeleteByKey: delete_by_key(&self, key: DirectHandle<Name>) = Self::delete_by_key);
rt::forward!(TestSequence<RuntimeTestRunner> as DeleteByKey: delete_by_key(&self, key: DirectHandle<Name>) = Self::delete_by_key);

pub trait DeleteByKey: Sized {
    unsafe fn delete_by_key(&self, key: DirectHandle<Name>);
}

rt::forward!(TestSequence<CSATestRunner> as CheckDataAtKey: check_data_at_key(&self, key: DirectHandle<Name>, expected_index_opt: optional_3<InternalIndex>, expected_value_opt: optional_3<Handle<Object>>, expected_details_opt: optional_3<PropertyDetails>) = Self::check_data_at_key);
rt::forward!(TestSequence<RuntimeTestRunner> as CheckDataAtKey: check_data_at_key(&self, key: DirectHandle<Name>, expected_index_opt: optional_3<InternalIndex>, expected_value_opt: optional_3<Handle<Object>>, expected_details_opt: optional_3<PropertyDetails>) = Self::check_data_at_key);

pub trait CheckDataAtKey: Sized {
    unsafe fn check_data_at_key(
        &self,
        key: DirectHandle<Name>,
        expected_index_opt: optional_3<InternalIndex>,
        expected_value_opt: optional_3<Handle<Object>>,
        expected_details_opt: optional_3<PropertyDetails>,
    );
}

rt::forward!(TestSequence<CSATestRunner> as CheckKeyAbsent: check_key_absent(&self, key: DirectHandle<Name>) = Self::check_key_absent);
rt::forward!(TestSequence<RuntimeTestRunner> as CheckKeyAbsent: check_key_absent(&self, key: DirectHandle<Name>) = Self::check_key_absent);

pub trait CheckKeyAbsent: Sized {
    unsafe fn check_key_absent(&self, key: DirectHandle<Name>);
}

rt::forward!(TestSequence<CSATestRunner> as CheckHasKey: check_has_key(&self, expected_key: Ptr<Key>) = Self::check_has_key);
rt::forward!(TestSequence<RuntimeTestRunner> as CheckHasKey: check_has_key(&self, expected_key: Ptr<Key>) = Self::check_has_key);
rt::forward!(TestSequence<CSATestRunner> as CheckCounts: check_counts(&self, capacity: optional_2<u32>, elements: optional_2<u32>, deleted: optional_2<u32>) = Self::check_counts);
rt::forward!(TestSequence<RuntimeTestRunner> as CheckCounts: check_counts(&self, capacity: optional_2<u32>, elements: optional_2<u32>, deleted: optional_2<u32>) = Self::check_counts);
rt::forward!(TestSequence<CSATestRunner> as CheckEnumerationOrder: check_enumeration_order(&self, keys: Ptr<vector<string, allocator<string>>>) = Self::check_enumeration_order);
rt::forward!(TestSequence<RuntimeTestRunner> as CheckEnumerationOrder: check_enumeration_order(&self, keys: Ptr<vector<string, allocator<string>>>) = Self::check_enumeration_order);
rt::forward!(TestSequence<CSATestRunner> as RehashInplace: rehash_inplace(&self) = Self::rehash_inplace);
rt::forward!(TestSequence<RuntimeTestRunner> as RehashInplace: rehash_inplace(&self) = Self::rehash_inplace);
rt::forward!(TestSequence<CSATestRunner> as Shrink: shrink(&self) = Self::shrink);
rt::forward!(TestSequence<RuntimeTestRunner> as Shrink: shrink(&self) = Self::shrink);
rt::forward!(TestSequence<CSATestRunner> as VerifyHeap: verify_heap(&self) = Self::verify_heap);
rt::forward!(TestSequence<RuntimeTestRunner> as VerifyHeap: verify_heap(&self) = Self::verify_heap);

pub trait Construct: Sized {
    unsafe fn construct(&self, isolate: Ptr<Isolate>, initial_capacity: u32);
}

pub unsafe fn make_distinct_details(ret: Ptr<vector<PropertyDetails, allocator<PropertyDetails>>>) {
    *ret.m() = vector::with_n_and_value_2(32, Ptr::to(&mut PropertyDetails::empty(PropertyCellType::NO_CELL)));
    let _result = rt::guard(ret);
    let mut i: i32 = 0;
    {
        let mut t = rt::room!([PropertyKind; 2]);
        *t.p().cast::<PropertyKind>().m() = PropertyKind::Accessor;
        *t.p().cast::<PropertyKind>().add(1).m() = PropertyKind::Accessor;
        let range = initializer_list::<PropertyKind>::of(t.p().raw());
        for kind in rt::values(range.begin(), range.end()) {
            let mut t_2 = rt::room!([PropertyConstness; 2]);
            *t_2.p().cast::<PropertyConstness>().m() = PropertyConstness::Const;
            *t_2.p().cast::<PropertyConstness>().add(1).m() = PropertyConstness::Mutable;
            let range_2 = initializer_list::<PropertyConstness>::of(t_2.p().raw());
            for constness in rt::values(range_2.begin(), range_2.end()) {
                let mut t_3 = rt::room!([bool; 2]);
                *t_3.p().cast::<bool>().m() = true;
                *t_3.p().cast::<bool>().add(1).m() = false;
                let range_3 = initializer_list::<bool>::of(t_3.p().raw());
                for writeable in rt::values(range_3.begin(), range_3.end()) {
                    let mut t_4 = rt::room!([bool; 2]);
                    *t_4.p().cast::<bool>().m() = true;
                    *t_4.p().cast::<bool>().add(1).m() = false;
                    let range_4 = initializer_list::<bool>::of(t_4.p().raw());
                    for enumerable in rt::values(range_4.begin(), range_4.end()) {
                        let mut t_5 = rt::room!([bool; 2]);
                        *t_5.p().cast::<bool>().m() = true;
                        *t_5.p().cast::<bool>().add(1).m() = false;
                        let range_5 = initializer_list::<bool>::of(t_5.p().raw());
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
                            let mut details =
                                PropertyDetails::with_kind(kind, attributes, PropertyCellType::NO_CELL, 0);
                            details = details.copy_with_constness(constness);
                            *ret.index_mut(i as usize).m() = details;
                            i = i.wrapping_add(1);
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
pub unsafe fn create_key_with_hash(isolate: Ptr<Isolate>, keys: Ptr<KeyCache>, key: Ptr<Key>) -> DirectHandle<Name> {
    let iter = keys.find_mut(key.str_.p());
    let key_symbol: Handle_2<Symbol>;
    if eq(iter, keys.end_mut()) {
        // We haven't seen the given string as a key in the current
        // TestSequence. Create it, fake its hash if requested and cache it.

        key_symbol = isolate.factory().new_symbol(AllocationType::Old);
        // We use the description field to store the original string key for
        // debugging.
        let description = <DirectHandle<String>>::from_handle(
            isolate.factory().new_string_from_ascii_checked(key.str_.c_str(), AllocationType::Young),
        );
        key_symbol
            .set_description(TaggedUnion::from_tagged(description.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let new_info = CachedKey { key_symbol, h1_override: key.h1_override, h2_override: key.h2_override };
        keys.index_copy_string_basic_string(key.str_.p()).assign(new_info.p());
        if key.h1_override.to_bool() || key.h2_override.to_bool() {
            let actual_hash = key_symbol.hash();
            let mut fake_hash = actual_hash as i32;
            if key.h1_override.to_bool() {
                let override_with = key.h1_override.value().value;
                // We cannot override h1 with 0 unless we also override h2 with a
                // non-zero value. Otherwise, the overall hash may become 0 (which is
                // forbidden) based on the (nondeterministic) choice of h2.
                check_implies!(
                    override_with == 0,
                    key.h2_override.to_bool() && key.h2_override.value().value != 0,
                    c"override_with == 0 implies key.h2_override && key.h2_override.value().value != 0"
                );
                fake_hash = ((override_with << H2_BITS) | h2(actual_hash) as u32) as i32;
            }
            if key.h2_override.to_bool() {
                // Unset  7 bits belonging to H2:
                fake_hash &= !((1 << H2_BITS) - 1);
                let override_with = key.h2_override.value().value;
                // Same as above, but for h2: Prevent accidentally creating 0 fake hash.
                check_implies!(
                    override_with == 0,
                    key.h1_override.to_bool() && key.h1_override.value().value != 0,
                    c"override_with == 0 implies key.h1_override && key.h1_override.value().value != 0"
                );
                let _cmp = cmp_lt_impl(key.h2_override.value().value, 1 << H2_BITS);
                rt::check!(_cmp, v8_fatal, c"key.h2_override.value().value < 1 << swiss_table::kH2Bits");
                fake_hash |= h2(override_with as u32) as i32;
            }
            // Prepare what to put into the hash field.
            let hash_field = Name::create_hash_field_value(fake_hash as u32, HashFieldType::Hash);
            let _cmp = cmp_ne_impl_u32(hash_field, 0);
            rt::check!(_cmp, v8_fatal, c"hash_field != 0");
            key_symbol.set_raw_hash_field(hash_field);
            check_eq_4!(fake_hash, key_symbol.hash(), c"fake_hash == key_symbol->hash()");
        }
        <DirectHandle<Name>>::from_handle_symbol(key_symbol)
    } else {
        // We've seen this key before. Return the cached version.
        let cached_info = iter.second.p();
        // Internal consistency check: Make sure that we didn't request something
        // else w.r.t. hash faking when using this key before. If so, the test case
        // would make inconsistent assumptions about how the hashes should be faked
        // and be broken.
        let _cmp = cmp_eq_impl_4(cached_info.h1_override.p(), key.h1_override.p());
        rt::check!(_cmp, v8_fatal, c"cached_info.h1_override == key.h1_override");
        let _cmp = cmp_eq_impl_4(cached_info.h2_override.p(), key.h2_override.p());
        rt::check!(_cmp, v8_fatal, c"cached_info.h2_override == key.h2_override");
        <DirectHandle<Name>>::from_handle_symbol(cached_info.key_symbol)
    }
}

pub static DISTINCT_PROPERTY_DETAILS: rt::Late<vector<PropertyDetails, allocator<PropertyDetails>>> =
    rt::Late::zeroed();

pub unsafe fn start_distinct_property_details() {
    make_distinct_details(DISTINCT_PROPERTY_DETAILS.start());
    rt::at_exit!(DISTINCT_PROPERTY_DETAILS.start());
}
