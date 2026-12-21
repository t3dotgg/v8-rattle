// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/orderedhashtable-unittest.cc

use crate::src::builtins::builtins_collections_gen::HashTableStartIndex;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::Object;
use crate::src::objects::ordered_hash_table::{
    EntryToIndex, KeyAt, NumberOfBuckets, NumberOfDeletedElements, NumberOfElements, OrderedHashMap, OrderedHashSet,
    OrderedHashTable, OrderedNameDictionary,
};
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestInfo};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_smi_smi;
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    UniquePtrOrderedHashTableTestOrderedHashMapDeletionTest,
    UniquePtrOrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest,
    UniquePtrOrderedHashTableTestOrderedHashMapDuplicateHashCodeTest,
    UniquePtrOrderedHashTableTestOrderedHashMapHandlerDeletionTest,
    UniquePtrOrderedHashTableTestOrderedHashMapHandlerInsertionTest,
    UniquePtrOrderedHashTableTestOrderedHashSetDeletionTest,
    UniquePtrOrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest,
    UniquePtrOrderedHashTableTestOrderedHashSetHandlerDeletionTest,
    UniquePtrOrderedHashTableTestOrderedHashSetHandlerInsertionTest,
    UniquePtrOrderedHashTableTestOrderedHashTableInsertionTest,
    UniquePtrOrderedHashTableTestOrderedNameDictionaryDeleteEntryTest,
    UniquePtrOrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest,
    UniquePtrOrderedHashTableTestOrderedNameDictionaryFindEntryTest,
    UniquePtrOrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest,
    UniquePtrOrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest,
    UniquePtrOrderedHashTableTestOrderedNameDictionaryInsertionTest,
    UniquePtrOrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest,
    UniquePtrOrderedHashTableTestOrderedNameDictionarySetEntryTest,
    UniquePtrOrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest,
    UniquePtrOrderedHashTableTestSmallOrderedHashMapDeletionTest,
    UniquePtrOrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest,
    UniquePtrOrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest,
    UniquePtrOrderedHashTableTestSmallOrderedHashMapGrowTest,
    UniquePtrOrderedHashTableTestSmallOrderedHashMapInsertionTest,
    UniquePtrOrderedHashTableTestSmallOrderedHashSetDeletionTest,
    UniquePtrOrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest,
    UniquePtrOrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest,
    UniquePtrOrderedHashTableTestSmallOrderedHashSetGrowTest,
    UniquePtrOrderedHashTableTestSmallOrderedHashSetInsertionTest,
    UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest,
    UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest,
    UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest,
    UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest,
    UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryInsertionTest,
    UniquePtrOrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest,
    UniquePtrOrderedHashTableTestSmallOrderedNameDictionarySetEntryTest,
    UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest,
    UniquePtrOrderedHashTableTestZeroSizeOrderedHashMapTest, UniquePtrOrderedHashTableTestZeroSizeOrderedHashSetTest,
    UniquePtrOrderedHashTableTestZeroSizeOrderedNameDictionaryTest,
};
#[cfg(feature = "unittests")]
use crate::src::base::logging::cmp_eq_impl_object;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::objects::orderedhashtable_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::objects::orderedhashtable_unittest::{
    test_empty_ordered_hash_table_ordered_hash_map, test_empty_ordered_hash_table_ordered_hash_set,
    test_empty_ordered_hash_table_ordered_name_dictionary,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_smi;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context;
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithNativeContext};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{allocator, make_unique};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::VectorObjectHandle;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{check, check_eq, check_lt, v8_fatal};
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::{
    AllocationType, SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, SMALL_ORDERED_HASH_SET_MIN_CAPACITY,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::base::logging::{cmp_eq_impl_lhs_internal_index, cmp_eq_impl_lhs_object_object};
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::{Handle, HandleScope, direct_handle_tagged};
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::maybe_handles::MaybeHandle;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_object::{is_ordered_name_dictionary, is_small_ordered_name_dictionary};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::internal_index::InternalIndex;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_objects::JSObject;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::name::{Name, Symbol};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::ordered_hash_table::{
    OrderedHashMapHandler, OrderedHashSetHandler, OrderedHashTableHandler, OrderedNameDictionaryHandler,
    SmallOrderedHashMap, SmallOrderedHashSet, SmallOrderedHashTable, SmallOrderedHashTableImpl,
    SmallOrderedNameDictionary,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::property_array::PropertyArray;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::property_details::{PropertyCellType, PropertyKind, READ_ONLY};
#[cfg(not(feature = "libv8.so"))]
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSetupShouldBeSpelledSetUp;
#[cfg(not(feature = "libv8.so"))]
use std::ptr;

pub unsafe fn copy_hash_code(from: DirectHandle<JSReceiver>, to: DirectHandle<JSReceiver>) {
    let hash = Smi::to_int(Object::get_hash(TaggedObject::from_tagged_impl(from.deref().base.base)));
    to.set_identity_hash(hash);
}

pub unsafe fn verify(isolate: Ptr<Isolate>, obj: DirectHandle<HeapObject>) {}

pub unsafe fn add(
    isolate: Ptr<Isolate>,
    table: Handle_2<OrderedHashMap>,
    key: Handle_2<String>,
    value: Handle_2<String>,
    details: PropertyDetails,
) -> Handle_2<OrderedHashMap> {
    OrderedHashMap::add(isolate, table, DirectHandle::from_handle_string(key), DirectHandle::from_handle_string(value))
        .to_handle_checked()
}

pub unsafe fn add_ordered_hash_set(
    isolate: Ptr<Isolate>,
    table: Handle_2<OrderedHashSet>,
    key: Handle_2<String>,
    value: Handle_2<String>,
    details: PropertyDetails,
) -> Handle_2<OrderedHashSet> {
    OrderedHashSet::add_handle(isolate, table, DirectHandle::from_handle_string(key)).to_handle_checked()
}

pub unsafe fn add_ordered_name_dictionary(
    isolate: Ptr<Isolate>,
    table: Handle_2<OrderedNameDictionary>,
    key: Handle_2<String>,
    value: Handle_2<String>,
    details: PropertyDetails,
) -> Handle_2<OrderedNameDictionary> {
    OrderedNameDictionary::add(
        isolate,
        table,
        DirectHandle::from_handle_string(key),
        DirectHandle::from_handle_string(value),
        details,
    )
    .to_handle_checked()
}

pub trait HasKey<Derived>: Sized {
    unsafe fn has_key(isolate: Ptr<Isolate>, table: Tagged<Derived>, key: TaggedObject) -> bool;
}

/// version for
/// OrderedHashMap, OrderedHashSet
pub unsafe fn has_key<T: Copy, const N: i32>(isolate: Ptr<Isolate>, table: Handle_2<T>, key: TaggedObject) -> bool
where
    OrderedHashTable<T, N>: HasKey<T>,
{
    <OrderedHashTable<T, N> as HasKey<T>>::has_key(isolate, table.deref(), key)
}

/// version for
/// OrderedHashTable, OrderedHashSet
pub unsafe fn delete<T: Copy, const N: i32, const M: i32, const K: i32, const L: i32>(
    isolate: Ptr<Isolate>,
    table: Handle_2<T>,
    key: TaggedObject,
) -> Handle_2<T>
where
    OrderedHashTable<T, N>:
        NumberOfElements + NumberOfBuckets + HashTableStartIndex + KeyAt + NumberOfDeletedElements + EntryToIndex,
{
    OrderedHashTable::<T, N>::delete::<M, K, L>(isolate, table.deref(), key);
    table
}

pub unsafe fn delete_ordered_name_dictionary(
    isolate: Ptr<Isolate>,
    table: Handle_2<OrderedNameDictionary>,
    key: TaggedObject,
) -> Handle_2<OrderedNameDictionary> {
    // OrderedNameDictionary doesn't have Delete, but only delete_entry, which
    // requires the key to be deleted to be present
    let entry = table.find_entry(isolate, key);
    if entry.is_not_found() {
        return table;
    }
    OrderedNameDictionary::delete_entry(isolate, table, entry)
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashSetInsertionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedHashSetInsertionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashSetInsertionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set = factory.new_small_ordered_hash_set(SMALL_ORDERED_HASH_SET_MIN_CAPACITY, AllocationType::Young);
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_elements(), c"0 == set->NumberOfElements()");
        // Add a new key.
        let key1 = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), isolate);
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"!set->HasKey(isolate, key1)");
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_direct_handle_smi(key1)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"set->HasKey(isolate, key1)");
        // Add existing key.
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_direct_handle_smi(key1)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"set->HasKey(isolate, key1)");
        let key2 = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(c"foo".p(), AllocationType::Young),
        );
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"!set->HasKey(isolate, key2)");
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_direct_handle(key2)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(2, set.number_of_elements(), c"2 == set->NumberOfElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"set->HasKey(isolate, key1)");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"set->HasKey(isolate, key2)");
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_direct_handle(key2)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(2, set.number_of_elements(), c"2 == set->NumberOfElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"set->HasKey(isolate, key1)");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"set->HasKey(isolate, key2)");
        let key3 = <DirectHandle<Symbol>>::from_handle(factory.new_symbol(AllocationType::Old));
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"!set->HasKey(isolate, key3)");
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_direct_handle_symbol(key3)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(3, set.number_of_elements(), c"3 == set->NumberOfElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"set->HasKey(isolate, key1)");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"set->HasKey(isolate, key2)");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"set->HasKey(isolate, key3)");
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_direct_handle_symbol(key3)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(3, set.number_of_elements(), c"3 == set->NumberOfElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"set->HasKey(isolate, key1)");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"set->HasKey(isolate, key2)");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"set->HasKey(isolate, key3)");
        let key4 = DirectHandle::<Object, Handle<Object>>::from_handle_heap_number(factory.new_heap_number_young(42.0));
        check!(!set.has_key(isolate, key4), c"!set->HasKey(isolate, key4)");
        set = SmallOrderedHashSet::add(isolate, set, key4).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(4, set.number_of_elements(), c"4 == set->NumberOfElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"set->HasKey(isolate, key1)");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"set->HasKey(isolate, key2)");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"set->HasKey(isolate, key3)");
        check!(set.has_key(isolate, key4), c"set->HasKey(isolate, key4)");
        set = SmallOrderedHashSet::add(isolate, set, key4).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(4, set.number_of_elements(), c"4 == set->NumberOfElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"set->HasKey(isolate, key1)");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"set->HasKey(isolate, key2)");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"set->HasKey(isolate, key3)");
        check!(set.has_key(isolate, key4), c"set->HasKey(isolate, key4)");
    }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedHashSetInsertion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 97)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 97), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 97), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedHashSetInsertionTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedHashSetInsertionTest>::new_ordered_hash_table_test_small_ordered_hash_set_insertion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashSetInsertionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_INSERTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashSetInsertionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetInsertionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetInsertionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetInsertionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetInsertionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetInsertionTest),
    pub setup:
        unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetInsertionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_INSERTION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashSetInsertionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashSetInsertionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashMapInsertionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedHashMapInsertionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashMapInsertionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map = factory.new_small_ordered_hash_map(SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_elements(), c"0 == map->NumberOfElements()");
        // Add a new key.
        let key1 = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), isolate);
        let value1 = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), isolate);
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"!map->HasKey(isolate, key1)");
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_smi(key1),
            DirectHandle::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"map->HasKey(isolate, key1)");
        // Add existing key.
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_smi(key1),
            DirectHandle::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"map->HasKey(isolate, key1)");
        let key2 = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(c"foo".p(), AllocationType::Young),
        );
        let value = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(c"foo".p(), AllocationType::Young),
        );
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"!map->HasKey(isolate, key2)");
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle(key2),
            DirectHandle::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(2, map.number_of_elements(), c"2 == map->NumberOfElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"map->HasKey(isolate, key1)");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"map->HasKey(isolate, key2)");
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle(key2),
            DirectHandle::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(2, map.number_of_elements(), c"2 == map->NumberOfElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"map->HasKey(isolate, key1)");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"map->HasKey(isolate, key2)");
        let key3 = <DirectHandle<Symbol>>::from_handle(factory.new_symbol(AllocationType::Old));
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"!map->HasKey(isolate, key3)");
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_symbol(key3),
            DirectHandle::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(3, map.number_of_elements(), c"3 == map->NumberOfElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"map->HasKey(isolate, key1)");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"map->HasKey(isolate, key2)");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"map->HasKey(isolate, key3)");
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_symbol(key3),
            DirectHandle::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(3, map.number_of_elements(), c"3 == map->NumberOfElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"map->HasKey(isolate, key1)");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"map->HasKey(isolate, key2)");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"map->HasKey(isolate, key3)");
        let key4 = DirectHandle::<Object, Handle<Object>>::from_handle_heap_number(factory.new_heap_number_young(42.0));
        check!(!map.has_key(isolate, key4), c"!map->HasKey(isolate, key4)");
        map = SmallOrderedHashMap::add(isolate, map, key4, DirectHandle::from_direct_handle(value)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(4, map.number_of_elements(), c"4 == map->NumberOfElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"map->HasKey(isolate, key1)");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"map->HasKey(isolate, key2)");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"map->HasKey(isolate, key3)");
        check!(map.has_key(isolate, key4), c"map->HasKey(isolate, key4)");
        map = SmallOrderedHashMap::add(isolate, map, key4, DirectHandle::from_direct_handle(value)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(4, map.number_of_elements(), c"4 == map->NumberOfElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"map->HasKey(isolate, key1)");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"map->HasKey(isolate, key2)");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"map->HasKey(isolate, key3)");
        check!(map.has_key(isolate, key4), c"map->HasKey(isolate, key4)");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_INSERTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_map_insertion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_INSERTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedHashMapInsertion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 178)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 178), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 178), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedHashMapInsertionTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedHashMapInsertionTest>::new_ordered_hash_table_test_small_ordered_hash_map_insertion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashMapInsertionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_INSERTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashMapInsertionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapInsertionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapInsertionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapInsertionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapInsertionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapInsertionTest),
    pub setup:
        unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapInsertionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_INSERTION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashMapInsertionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashMapInsertionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set = factory.new_small_ordered_hash_set(SMALL_ORDERED_HASH_SET_MIN_CAPACITY, AllocationType::Young);
        let key1 = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_direct_handle_js_object(key1))
            .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_js_object(key1)), c"set->HasKey(isolate, key1)");
        let key2 = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        copy_hash_code(
            DirectHandle::from_direct_handle_js_object(key1),
            DirectHandle::from_direct_handle_js_object(key2),
        );
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_direct_handle_js_object(key2))
            .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(2, set.number_of_elements(), c"2 == set->NumberOfElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_js_object(key1)), c"set->HasKey(isolate, key1)");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_js_object(key2)), c"set->HasKey(isolate, key2)");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_set_duplicate_hash_code_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedHashSetDuplicateHashCode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 261)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 261), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 261), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest>::new_ordered_hash_table_test_small_ordered_hash_set_duplicate_hash_code_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map = factory.new_small_ordered_hash_map(SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        let value = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        let key1 = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_js_object(key1),
            DirectHandle::from_direct_handle_js_object(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_js_object(key1)), c"map->HasKey(isolate, key1)");
        let key2 = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        copy_hash_code(
            DirectHandle::from_direct_handle_js_object(key1),
            DirectHandle::from_direct_handle_js_object(key2),
        );
        check!(
            !Object::same_value(
                TaggedObject::from_tagged_impl(key1.deref().base.base),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!Object::SameValue(*key1, *key2)"
        );
        let hash1 = Object::get_hash(TaggedObject::from_tagged_impl(key1.deref().base.base));
        let hash2 = Object::get_hash(TaggedObject::from_tagged_impl(key2.deref().base.base));
        let _cmp = cmp_eq_impl_lhs_object_object(hash1, hash2);
        rt::check!(_cmp, v8_fatal, c"hash1 == hash2");
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_js_object(key2),
            DirectHandle::from_direct_handle_js_object(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(2, map.number_of_elements(), c"2 == map->NumberOfElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_js_object(key1)), c"map->HasKey(isolate, key1)");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_js_object(key2)), c"map->HasKey(isolate, key2)");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_map_duplicate_hash_code_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedHashMapDuplicateHashCode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 285)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 285), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 285), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest>::new_ordered_hash_table_test_small_ordered_hash_map_duplicate_hash_code_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashSetGrowTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedHashSetGrowTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashSetGrowTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set = factory.new_small_ordered_hash_set(SMALL_ORDERED_HASH_SET_MIN_CAPACITY, AllocationType::Young);
        rt::scoped!(VectorObjectHandle, keys = VectorObjectHandle::new());
        for i in 0..254i32 {
            let key = Handle::<Smi>::with_object_smi(Smi::from_int(i), isolate);
            keys.push_back_move(Handle::<Object>::from_handle_smi(key));
        }
        for i in 0..4usize {
            set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_handle(*keys.index_mut(i)))
                .to_handle_checked();
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        }
        for i in 0..4usize {
            check!(
                set.has_key(isolate, DirectHandle::from_handle(*keys.index_mut(i))),
                c"set->HasKey(isolate, keys[i])"
            );
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        }
        check_eq!(4, set.number_of_elements(), c"4 == set->NumberOfElements()");
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        for i in 4..8usize {
            set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_handle(*keys.index_mut(i)))
                .to_handle_checked();
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        }
        for i in 0..8usize {
            check!(
                set.has_key(isolate, DirectHandle::from_handle(*keys.index_mut(i))),
                c"set->HasKey(isolate, keys[i])"
            );
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        }
        check_eq!(8, set.number_of_elements(), c"8 == set->NumberOfElements()");
        check_eq!(4, set.number_of_buckets(), c"4 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        for i in 8..16usize {
            set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_handle(*keys.index_mut(i)))
                .to_handle_checked();
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        }
        for i in 0..16usize {
            check!(
                set.has_key(isolate, DirectHandle::from_handle(*keys.index_mut(i))),
                c"set->HasKey(isolate, keys[i])"
            );
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        }
        check_eq!(16, set.number_of_elements(), c"16 == set->NumberOfElements()");
        check_eq!(8, set.number_of_buckets(), c"8 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        for i in 16..32usize {
            set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_handle(*keys.index_mut(i)))
                .to_handle_checked();
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        }
        for i in 0..32usize {
            check!(
                set.has_key(isolate, DirectHandle::from_handle(*keys.index_mut(i))),
                c"set->HasKey(isolate, keys[i])"
            );
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        }
        check_eq!(32, set.number_of_elements(), c"32 == set->NumberOfElements()");
        check_eq!(16, set.number_of_buckets(), c"16 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        for i in 32..64usize {
            set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_handle(*keys.index_mut(i)))
                .to_handle_checked();
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        }
        for i in 0..64usize {
            check!(
                set.has_key(isolate, DirectHandle::from_handle(*keys.index_mut(i))),
                c"set->HasKey(isolate, keys[i])"
            );
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        }
        check_eq!(64, set.number_of_elements(), c"64 == set->NumberOfElements()");
        check_eq!(32, set.number_of_buckets(), c"32 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        for i in 64..128usize {
            set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_handle(*keys.index_mut(i)))
                .to_handle_checked();
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        }
        for i in 0..128usize {
            check!(
                set.has_key(isolate, DirectHandle::from_handle(*keys.index_mut(i))),
                c"set->HasKey(isolate, keys[i])"
            );
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        }
        check_eq!(128, set.number_of_elements(), c"128 == set->NumberOfElements()");
        check_eq!(64, set.number_of_buckets(), c"64 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        for i in 128..254usize {
            set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_handle(*keys.index_mut(i)))
                .to_handle_checked();
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        }
        for i in 0..254usize {
            check!(
                set.has_key(isolate, DirectHandle::from_handle(*keys.index_mut(i))),
                c"set->HasKey(isolate, keys[i])"
            );
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        }
        check_eq!(254, set.number_of_elements(), c"254 == set->NumberOfElements()");
        check_eq!(127, set.number_of_buckets(), c"127 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_GROW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_set_grow_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_GROW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedHashSetGrow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 315)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 315), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 315), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedHashSetGrowTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedHashSetGrowTest>::new_ordered_hash_table_test_small_ordered_hash_set_grow_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashSetGrowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_GROW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashSetGrowTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetGrowTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetGrowTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetGrowTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetGrowTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetGrowTest),
    pub setup: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetGrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_GROW_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashSetGrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashSetGrowTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashMapGrowTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedHashMapGrowTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashMapGrowTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map = factory.new_small_ordered_hash_map(SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        rt::scoped!(VectorObjectHandle, keys = VectorObjectHandle::new());
        for i in 0..254i32 {
            let key = Handle::<Smi>::with_object_smi(Smi::from_int(i), isolate);
            keys.push_back_move(Handle::<Object>::from_handle_smi(key));
        }
        for i in 0..4usize {
            map = SmallOrderedHashMap::add(
                isolate,
                map,
                DirectHandle::from_handle(*keys.index_mut(i)),
                DirectHandle::from_handle(*keys.index_mut(i)),
            )
            .to_handle_checked();
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        }
        for i in 0..4usize {
            check!(
                map.has_key(isolate, DirectHandle::from_handle(*keys.index_mut(i))),
                c"map->HasKey(isolate, keys[i])"
            );
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        }
        check_eq!(4, map.number_of_elements(), c"4 == map->NumberOfElements()");
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        for i in 4..8usize {
            map = SmallOrderedHashMap::add(
                isolate,
                map,
                DirectHandle::from_handle(*keys.index_mut(i)),
                DirectHandle::from_handle(*keys.index_mut(i)),
            )
            .to_handle_checked();
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        }
        for i in 0..8usize {
            check!(
                map.has_key(isolate, DirectHandle::from_handle(*keys.index_mut(i))),
                c"map->HasKey(isolate, keys[i])"
            );
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        }
        check_eq!(8, map.number_of_elements(), c"8 == map->NumberOfElements()");
        check_eq!(4, map.number_of_buckets(), c"4 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        for i in 8..16usize {
            map = SmallOrderedHashMap::add(
                isolate,
                map,
                DirectHandle::from_handle(*keys.index_mut(i)),
                DirectHandle::from_handle(*keys.index_mut(i)),
            )
            .to_handle_checked();
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        }
        for i in 0..16usize {
            check!(
                map.has_key(isolate, DirectHandle::from_handle(*keys.index_mut(i))),
                c"map->HasKey(isolate, keys[i])"
            );
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        }
        check_eq!(16, map.number_of_elements(), c"16 == map->NumberOfElements()");
        check_eq!(8, map.number_of_buckets(), c"8 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        for i in 16..32usize {
            map = SmallOrderedHashMap::add(
                isolate,
                map,
                DirectHandle::from_handle(*keys.index_mut(i)),
                DirectHandle::from_handle(*keys.index_mut(i)),
            )
            .to_handle_checked();
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        }
        for i in 0..32usize {
            check!(
                map.has_key(isolate, DirectHandle::from_handle(*keys.index_mut(i))),
                c"map->HasKey(isolate, keys[i])"
            );
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        }
        check_eq!(32, map.number_of_elements(), c"32 == map->NumberOfElements()");
        check_eq!(16, map.number_of_buckets(), c"16 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        for i in 32..64usize {
            map = SmallOrderedHashMap::add(
                isolate,
                map,
                DirectHandle::from_handle(*keys.index_mut(i)),
                DirectHandle::from_handle(*keys.index_mut(i)),
            )
            .to_handle_checked();
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        }
        for i in 0..64usize {
            check!(
                map.has_key(isolate, DirectHandle::from_handle(*keys.index_mut(i))),
                c"map->HasKey(isolate, keys[i])"
            );
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        }
        check_eq!(64, map.number_of_elements(), c"64 == map->NumberOfElements()");
        check_eq!(32, map.number_of_buckets(), c"32 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        for i in 64..128usize {
            map = SmallOrderedHashMap::add(
                isolate,
                map,
                DirectHandle::from_handle(*keys.index_mut(i)),
                DirectHandle::from_handle(*keys.index_mut(i)),
            )
            .to_handle_checked();
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        }
        for i in 0..128usize {
            check!(
                map.has_key(isolate, DirectHandle::from_handle(*keys.index_mut(i))),
                c"map->HasKey(isolate, keys[i])"
            );
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        }
        check_eq!(128, map.number_of_elements(), c"128 == map->NumberOfElements()");
        check_eq!(64, map.number_of_buckets(), c"64 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        for i in 128..254usize {
            map = SmallOrderedHashMap::add(
                isolate,
                map,
                DirectHandle::from_handle(*keys.index_mut(i)),
                DirectHandle::from_handle(*keys.index_mut(i)),
            )
            .to_handle_checked();
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        }
        for i in 0..254usize {
            check!(
                map.has_key(isolate, DirectHandle::from_handle(*keys.index_mut(i))),
                c"map->HasKey(isolate, keys[i])"
            );
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        }
        check_eq!(254, map.number_of_elements(), c"254 == map->NumberOfElements()");
        check_eq!(127, map.number_of_buckets(), c"127 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_GROW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_map_grow_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_GROW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedHashMapGrow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 433)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 433), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 433), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedHashMapGrowTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedHashMapGrowTest>::new_ordered_hash_table_test_small_ordered_hash_map_grow_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashMapGrowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_GROW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashMapGrowTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapGrowTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapGrowTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapGrowTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapGrowTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapGrowTest),
    pub setup: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapGrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_GROW_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashMapGrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashMapGrowTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashTableInsertionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedHashTableInsertionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashTableInsertionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map = factory.new_ordered_hash_map();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_elements(), c"0 == map->NumberOfElements()");
        // Add a new key.
        let key1 = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), isolate);
        let value1 = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_smi(key1),
            DirectHandle::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        // Add existing key.
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_smi(key1),
            DirectHandle::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let key2 = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(c"foo".p(), AllocationType::Young),
        );
        let value = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(c"bar".p(), AllocationType::Young),
        );
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle(key2),
            DirectHandle::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(2, map.number_of_elements(), c"2 == map->NumberOfElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle(key2),
            DirectHandle::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(2, map.number_of_elements(), c"2 == map->NumberOfElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        let key3 = <DirectHandle<Symbol>>::from_handle(factory.new_symbol(AllocationType::Old));
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_symbol(key3),
            DirectHandle::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(3, map.number_of_elements(), c"3 == map->NumberOfElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_symbol(key3),
            DirectHandle::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(3, map.number_of_elements(), c"3 == map->NumberOfElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        let key4 = DirectHandle::<Object, Handle<Object>>::from_handle_heap_number(factory.new_heap_number_young(42.0));
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(isolate, map.deref(), key4.deref_object()),
            c"!OrderedHashMap::HasKey(isolate, *map, *key4)"
        );
        map = OrderedHashMap::add(isolate, map, key4, DirectHandle::from_direct_handle(value)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(4, map.number_of_elements(), c"4 == map->NumberOfElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(isolate, map.deref(), key4.deref_object()),
            c"OrderedHashMap::HasKey(isolate, *map, *key4)"
        );
        map = OrderedHashMap::add(isolate, map, key4, DirectHandle::from_direct_handle(value)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(4, map.number_of_elements(), c"4 == map->NumberOfElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(isolate, map.deref(), key4.deref_object()),
            c"OrderedHashMap::HasKey(isolate, *map, *key4)"
        );
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_TABLE_INSERTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_hash_table_insertion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_TABLE_INSERTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedHashTableInsertion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 558)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 558), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 558), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedHashTableInsertionTest>(TestFactoryImpl::<OrderedHashTableTestOrderedHashTableInsertionTest>::new_ordered_hash_table_test_ordered_hash_table_insertion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashTableInsertionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_HASH_TABLE_INSERTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashTableInsertionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedHashTableInsertionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedHashTableInsertionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedHashTableInsertionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedHashTableInsertionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedHashTableInsertionTest),
    pub setup: unsafe fn(*mut OrderedHashTableTestOrderedHashTableInsertionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_TABLE_INSERTION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashTableInsertionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedHashTableInsertionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map = factory.new_ordered_hash_map();
        let key1 = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        let value = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_js_object(key1),
            DirectHandle::from_direct_handle_js_object(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let key2 = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        copy_hash_code(
            DirectHandle::from_direct_handle_js_object(key1),
            DirectHandle::from_direct_handle_js_object(key2),
        );
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_js_object(key2),
            DirectHandle::from_direct_handle_js_object(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(2, map.number_of_elements(), c"2 == map->NumberOfElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_hash_map_duplicate_hash_code_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedHashMapDuplicateHashCode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 641)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 641), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 641), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedHashMapDuplicateHashCodeTest>(TestFactoryImpl::<OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest>::new_ordered_hash_table_test_ordered_hash_map_duplicate_hash_code_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashMapDuplicateHashCodeTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest),
    pub setup:
        unsafe fn(*mut OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashMapDuplicateHashCodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedHashMapDuplicateHashCodeTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashMapDeletionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedHashMapDeletionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashMapDeletionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let value1 = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), isolate);
        let value = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(c"bar".p(), AllocationType::Young),
        );
        let mut map = factory.new_ordered_hash_map();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_elements(), c"0 == map->NumberOfElements()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        // Delete from an empty hash table
        let key1 = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::delete::<
                { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
                { OrderedHashMap::PREFIX_SIZE },
            >(isolate, map.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"!OrderedHashMap::Delete(isolate, *map, *key1)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_elements(), c"0 == map->NumberOfElements()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_smi(key1),
            DirectHandle::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        // Delete single existing key
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::delete::<
                { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
                { OrderedHashMap::PREFIX_SIZE },
            >(isolate, map.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"OrderedHashMap::Delete(isolate, *map, *key1)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_elements(), c"0 == map->NumberOfElements()");
        check_eq!(1, map.number_of_deleted_elements(), c"1 == map->NumberOfDeletedElements()");
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_smi(key1),
            DirectHandle::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check_eq!(1, map.number_of_deleted_elements(), c"1 == map->NumberOfDeletedElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let key2 = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(c"foo".p(), AllocationType::Young),
        );
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle(key2),
            DirectHandle::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(2, map.number_of_elements(), c"2 == map->NumberOfElements()");
        check_eq!(1, map.number_of_deleted_elements(), c"1 == map->NumberOfDeletedElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        let key3 = <DirectHandle<Symbol>>::from_handle(factory.new_symbol(AllocationType::Old));
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_symbol(key3),
            DirectHandle::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(3, map.number_of_elements(), c"3 == map->NumberOfElements()");
        check_eq!(1, map.number_of_deleted_elements(), c"1 == map->NumberOfDeletedElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        // Delete multiple existing keys
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::delete::<
                { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
                { OrderedHashMap::PREFIX_SIZE },
            >(isolate, map.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"OrderedHashMap::Delete(isolate, *map, *key1)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(2, map.number_of_elements(), c"2 == map->NumberOfElements()");
        check_eq!(2, map.number_of_deleted_elements(), c"2 == map->NumberOfDeletedElements()");
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::delete::<
                { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
                { OrderedHashMap::PREFIX_SIZE },
            >(isolate, map.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"OrderedHashMap::Delete(isolate, *map, *key2)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check_eq!(3, map.number_of_deleted_elements(), c"3 == map->NumberOfDeletedElements()");
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::delete::<
                { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
                { OrderedHashMap::PREFIX_SIZE },
            >(isolate, map.deref(), TaggedObject::from_tagged_impl(key3.deref().base.base)),
            c"OrderedHashMap::Delete(isolate, *map, *key3)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_elements(), c"0 == map->NumberOfElements()");
        check_eq!(4, map.number_of_deleted_elements(), c"4 == map->NumberOfDeletedElements()");
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        // Delete non existent key from non new hash table
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::delete::<
                { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
                { OrderedHashMap::PREFIX_SIZE },
            >(isolate, map.deref(), TaggedObject::from_tagged_impl(key3.deref().base.base)),
            c"!OrderedHashMap::Delete(isolate, *map, *key3)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_elements(), c"0 == map->NumberOfElements()");
        check_eq!(4, map.number_of_deleted_elements(), c"4 == map->NumberOfDeletedElements()");
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        // Delete non existent key from non empty hash table
        map = OrderedHashTable::<OrderedHashMap, 2>::shrink(isolate, map);
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_smi(key1),
            DirectHandle::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::delete::<
                { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
                { OrderedHashMap::PREFIX_SIZE },
            >(isolate, map.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"!OrderedHashMap::Delete(isolate, *map, *key2)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DELETION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_hash_map_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DELETION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedHashMapDeletion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 666)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 666), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 666), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedHashMapDeletionTest>(TestFactoryImpl::<OrderedHashTableTestOrderedHashMapDeletionTest>::new_ordered_hash_table_test_ordered_hash_map_deletion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashMapDeletionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DELETION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashMapDeletionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedHashMapDeletionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedHashMapDeletionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedHashMapDeletionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedHashMapDeletionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedHashMapDeletionTest),
    pub setup: unsafe fn(*mut OrderedHashTableTestOrderedHashMapDeletionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashMapDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedHashMapDeletionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashMapDeletionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedHashMapDeletionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashMapDeletionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let value1 = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), isolate);
        let value = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(c"bar".p(), AllocationType::Young),
        );
        let mut map = factory.new_small_ordered_hash_map(SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_elements(), c"0 == map->NumberOfElements()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        // Delete from an empty hash table
        let key1 = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !SmallOrderedHashMap::delete(isolate, map.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"!SmallOrderedHashMap::Delete(isolate, *map, *key1)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_elements(), c"0 == map->NumberOfElements()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"!map->HasKey(isolate, key1)");
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_smi(key1),
            DirectHandle::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"map->HasKey(isolate, key1)");
        // Delete single existing key
        check!(
            SmallOrderedHashMap::delete(isolate, map.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"SmallOrderedHashMap::Delete(isolate, *map, *key1)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_elements(), c"0 == map->NumberOfElements()");
        check_eq!(1, map.number_of_deleted_elements(), c"1 == map->NumberOfDeletedElements()");
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"!map->HasKey(isolate, key1)");
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_smi(key1),
            DirectHandle::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check_eq!(1, map.number_of_deleted_elements(), c"1 == map->NumberOfDeletedElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"map->HasKey(isolate, key1)");
        let key2 = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(c"foo".p(), AllocationType::Young),
        );
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"!map->HasKey(isolate, key2)");
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle(key2),
            DirectHandle::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(2, map.number_of_elements(), c"2 == map->NumberOfElements()");
        check_eq!(1, map.number_of_deleted_elements(), c"1 == map->NumberOfDeletedElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"map->HasKey(isolate, key2)");
        let key3 = <DirectHandle<Symbol>>::from_handle(factory.new_symbol(AllocationType::Old));
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"!map->HasKey(isolate, key3)");
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_symbol(key3),
            DirectHandle::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(3, map.number_of_elements(), c"3 == map->NumberOfElements()");
        check_eq!(1, map.number_of_deleted_elements(), c"1 == map->NumberOfDeletedElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"map->HasKey(isolate, key1)");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"map->HasKey(isolate, key2)");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"map->HasKey(isolate, key3)");
        // Delete multiple existing keys
        check!(
            SmallOrderedHashMap::delete(isolate, map.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"SmallOrderedHashMap::Delete(isolate, *map, *key1)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(2, map.number_of_elements(), c"2 == map->NumberOfElements()");
        check_eq!(2, map.number_of_deleted_elements(), c"2 == map->NumberOfDeletedElements()");
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"!map->HasKey(isolate, key1)");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"map->HasKey(isolate, key2)");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"map->HasKey(isolate, key3)");
        check!(
            SmallOrderedHashMap::delete(isolate, map.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"SmallOrderedHashMap::Delete(isolate, *map, *key2)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check_eq!(3, map.number_of_deleted_elements(), c"3 == map->NumberOfDeletedElements()");
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"!map->HasKey(isolate, key1)");
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"!map->HasKey(isolate, key2)");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"map->HasKey(isolate, key3)");
        check!(
            SmallOrderedHashMap::delete(isolate, map.deref(), TaggedObject::from_tagged_impl(key3.deref().base.base)),
            c"SmallOrderedHashMap::Delete(isolate, *map, *key3)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_elements(), c"0 == map->NumberOfElements()");
        check_eq!(4, map.number_of_deleted_elements(), c"4 == map->NumberOfDeletedElements()");
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"!map->HasKey(isolate, key1)");
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"!map->HasKey(isolate, key2)");
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"!map->HasKey(isolate, key3)");
        // Delete non existent key from non new hash table
        check!(
            !SmallOrderedHashMap::delete(isolate, map.deref(), TaggedObject::from_tagged_impl(key3.deref().base.base)),
            c"!SmallOrderedHashMap::Delete(isolate, *map, *key3)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_elements(), c"0 == map->NumberOfElements()");
        check_eq!(4, map.number_of_deleted_elements(), c"4 == map->NumberOfDeletedElements()");
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"!map->HasKey(isolate, key1)");
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"!map->HasKey(isolate, key2)");
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"!map->HasKey(isolate, key3)");
        // Delete non existent key from non empty hash table
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_smi(key1),
            DirectHandle::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"map->HasKey(isolate, key1)");
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"!map->HasKey(isolate, key2)");
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"!map->HasKey(isolate, key3)");
        check!(
            !SmallOrderedHashMap::delete(isolate, map.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"!SmallOrderedHashMap::Delete(isolate, *map, *key2)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"map->HasKey(isolate, key1)");
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"!map->HasKey(isolate, key2)");
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"!map->HasKey(isolate, key3)");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DELETION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_map_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DELETION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedHashMapDeletion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 788)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 788), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 788), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedHashMapDeletionTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedHashMapDeletionTest>::new_ordered_hash_table_test_small_ordered_hash_map_deletion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashMapDeletionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DELETION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashMapDeletionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapDeletionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapDeletionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapDeletionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapDeletionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapDeletionTest),
    pub setup:
        unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapDeletionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashMapDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashMapDeletionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map = factory.new_ordered_hash_map();
        let key1 = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        let value = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_js_object(key1),
            DirectHandle::from_direct_handle_js_object(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let key2 = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        copy_hash_code(
            DirectHandle::from_direct_handle_js_object(key1),
            DirectHandle::from_direct_handle_js_object(key2),
        );
        // We shouldn't be able to delete the key!
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::delete::<
                { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
                { OrderedHashMap::PREFIX_SIZE },
            >(isolate, map.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"!OrderedHashMap::Delete(isolate, *map, *key2)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_DELETION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_hash_map_duplicate_hash_code_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_DELETION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedHashMapDuplicateHashCodeDeletion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 909)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 909), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 909), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest>(TestFactoryImpl::<OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest>::new_ordered_hash_table_test_ordered_hash_map_duplicate_hash_code_deletion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_DELETION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map = factory.new_small_ordered_hash_map(SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        let key1 = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        let value = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_js_object(key1),
            DirectHandle::from_direct_handle_js_object(value),
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_js_object(key1)), c"map->HasKey(isolate, key1)");
        let key2 = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        copy_hash_code(
            DirectHandle::from_direct_handle_js_object(key1),
            DirectHandle::from_direct_handle_js_object(key2),
        );
        // We shouldn't be able to delete the key!
        check!(
            !SmallOrderedHashMap::delete(isolate, map.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"!SmallOrderedHashMap::Delete(isolate, *map, *key2)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_map(map));
        check_eq!(2, map.number_of_buckets(), c"2 == map->NumberOfBuckets()");
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check_eq!(0, map.number_of_deleted_elements(), c"0 == map->NumberOfDeletedElements()");
        check!(map.has_key(isolate, DirectHandle::from_direct_handle_js_object(key1)), c"map->HasKey(isolate, key1)");
        check!(!map.has_key(isolate, DirectHandle::from_direct_handle_js_object(key2)), c"!map->HasKey(isolate, key2)");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_DELETION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_map_duplicate_hash_code_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_DELETION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedHashMapDuplicateHashCodeDeletion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 937)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 937), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 937), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest>::new_ordered_hash_table_test_small_ordered_hash_map_duplicate_hash_code_deletion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_DELETION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashSetDeletionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedHashSetDeletionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashSetDeletionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set = factory.new_ordered_hash_set();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_elements(), c"0 == set->NumberOfElements()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        // Delete from an empty hash table
        let key1 = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::delete::<
                { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
                { OrderedHashSet::PREFIX_SIZE },
            >(isolate, set.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"!OrderedHashSet::Delete(isolate, *set, *key1)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_elements(), c"0 == set->NumberOfElements()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        set = OrderedHashSet::add_handle(isolate, set, DirectHandle::from_direct_handle_smi(key1)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        // Delete single existing key
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::delete::<
                { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
                { OrderedHashSet::PREFIX_SIZE },
            >(isolate, set.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"OrderedHashSet::Delete(isolate, *set, *key1)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_elements(), c"0 == set->NumberOfElements()");
        check_eq!(1, set.number_of_deleted_elements(), c"1 == set->NumberOfDeletedElements()");
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        set = OrderedHashSet::add_handle(isolate, set, DirectHandle::from_direct_handle_smi(key1)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check_eq!(1, set.number_of_deleted_elements(), c"1 == set->NumberOfDeletedElements()");
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        let key2 = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(c"foo".p(), AllocationType::Young),
        );
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        set = OrderedHashSet::add_handle(isolate, set, DirectHandle::from_direct_handle(key2)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(2, set.number_of_elements(), c"2 == set->NumberOfElements()");
        check_eq!(1, set.number_of_deleted_elements(), c"1 == set->NumberOfDeletedElements()");
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        let key3 = <DirectHandle<Symbol>>::from_handle(factory.new_symbol(AllocationType::Old));
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        set =
            OrderedHashSet::add_handle(isolate, set, DirectHandle::from_direct_handle_symbol(key3)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(3, set.number_of_elements(), c"3 == set->NumberOfElements()");
        check_eq!(1, set.number_of_deleted_elements(), c"1 == set->NumberOfDeletedElements()");
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        // Delete multiple existing keys
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::delete::<
                { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
                { OrderedHashSet::PREFIX_SIZE },
            >(isolate, set.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"OrderedHashSet::Delete(isolate, *set, *key1)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(2, set.number_of_elements(), c"2 == set->NumberOfElements()");
        check_eq!(2, set.number_of_deleted_elements(), c"2 == set->NumberOfDeletedElements()");
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::delete::<
                { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
                { OrderedHashSet::PREFIX_SIZE },
            >(isolate, set.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"OrderedHashSet::Delete(isolate, *set, *key2)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check_eq!(3, set.number_of_deleted_elements(), c"3 == set->NumberOfDeletedElements()");
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::delete::<
                { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
                { OrderedHashSet::PREFIX_SIZE },
            >(isolate, set.deref(), TaggedObject::from_tagged_impl(key3.deref().base.base)),
            c"OrderedHashSet::Delete(isolate, *set, *key3)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_elements(), c"0 == set->NumberOfElements()");
        check_eq!(4, set.number_of_deleted_elements(), c"4 == set->NumberOfDeletedElements()");
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        // Delete non existent key from non new hash table
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::delete::<
                { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
                { OrderedHashSet::PREFIX_SIZE },
            >(isolate, set.deref(), TaggedObject::from_tagged_impl(key3.deref().base.base)),
            c"!OrderedHashSet::Delete(isolate, *set, *key3)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_elements(), c"0 == set->NumberOfElements()");
        check_eq!(4, set.number_of_deleted_elements(), c"4 == set->NumberOfDeletedElements()");
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        // Delete non existent key from non empty hash table
        set = OrderedHashTable::<OrderedHashSet, 1>::shrink(isolate, set);
        set = OrderedHashSet::add_handle(isolate, set, DirectHandle::from_direct_handle_smi(key1)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::delete::<
                { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
                { OrderedHashSet::PREFIX_SIZE },
            >(isolate, set.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"!OrderedHashSet::Delete(isolate, *set, *key2)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_DELETION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_hash_set_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_DELETION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedHashSetDeletion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 965)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 965), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 965), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedHashSetDeletionTest>(TestFactoryImpl::<OrderedHashTableTestOrderedHashSetDeletionTest>::new_ordered_hash_table_test_ordered_hash_set_deletion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashSetDeletionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_DELETION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashSetDeletionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedHashSetDeletionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedHashSetDeletionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedHashSetDeletionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedHashSetDeletionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedHashSetDeletionTest),
    pub setup: unsafe fn(*mut OrderedHashTableTestOrderedHashSetDeletionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashSetDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedHashSetDeletionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashSetDeletionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedHashSetDeletionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashSetDeletionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set = factory.new_small_ordered_hash_set(SMALL_ORDERED_HASH_SET_MIN_CAPACITY, AllocationType::Young);
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_elements(), c"0 == set->NumberOfElements()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        // Delete from an empty hash table
        let key1 = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !SmallOrderedHashSet::delete(isolate, set.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"!SmallOrderedHashSet::Delete(isolate, *set, *key1)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_elements(), c"0 == set->NumberOfElements()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"!set->HasKey(isolate, key1)");
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_direct_handle_smi(key1)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"set->HasKey(isolate, key1)");
        // Delete single existing key
        check!(
            SmallOrderedHashSet::delete(isolate, set.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"SmallOrderedHashSet::Delete(isolate, *set, *key1)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_elements(), c"0 == set->NumberOfElements()");
        check_eq!(1, set.number_of_deleted_elements(), c"1 == set->NumberOfDeletedElements()");
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"!set->HasKey(isolate, key1)");
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_direct_handle_smi(key1)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check_eq!(1, set.number_of_deleted_elements(), c"1 == set->NumberOfDeletedElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"set->HasKey(isolate, key1)");
        let key2 = <DirectHandle<String>>::from_handle(
            factory.new_string_from_ascii_checked(c"foo".p(), AllocationType::Young),
        );
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"!set->HasKey(isolate, key2)");
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_direct_handle(key2)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(2, set.number_of_elements(), c"2 == set->NumberOfElements()");
        check_eq!(1, set.number_of_deleted_elements(), c"1 == set->NumberOfDeletedElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"set->HasKey(isolate, key2)");
        let key3 = <DirectHandle<Symbol>>::from_handle(factory.new_symbol(AllocationType::Old));
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"!set->HasKey(isolate, key3)");
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_direct_handle_symbol(key3)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(3, set.number_of_elements(), c"3 == set->NumberOfElements()");
        check_eq!(1, set.number_of_deleted_elements(), c"1 == set->NumberOfDeletedElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"set->HasKey(isolate, key1)");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"set->HasKey(isolate, key2)");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"set->HasKey(isolate, key3)");
        // Delete multiple existing keys
        check!(
            SmallOrderedHashSet::delete(isolate, set.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"SmallOrderedHashSet::Delete(isolate, *set, *key1)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(2, set.number_of_elements(), c"2 == set->NumberOfElements()");
        check_eq!(2, set.number_of_deleted_elements(), c"2 == set->NumberOfDeletedElements()");
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"!set->HasKey(isolate, key1)");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"set->HasKey(isolate, key2)");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"set->HasKey(isolate, key3)");
        check!(
            SmallOrderedHashSet::delete(isolate, set.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"SmallOrderedHashSet::Delete(isolate, *set, *key2)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check_eq!(3, set.number_of_deleted_elements(), c"3 == set->NumberOfDeletedElements()");
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"!set->HasKey(isolate, key1)");
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"!set->HasKey(isolate, key2)");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"set->HasKey(isolate, key3)");
        check!(
            SmallOrderedHashSet::delete(isolate, set.deref(), TaggedObject::from_tagged_impl(key3.deref().base.base)),
            c"SmallOrderedHashSet::Delete(isolate, *set, *key3)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_elements(), c"0 == set->NumberOfElements()");
        check_eq!(4, set.number_of_deleted_elements(), c"4 == set->NumberOfDeletedElements()");
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"!set->HasKey(isolate, key1)");
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"!set->HasKey(isolate, key2)");
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"!set->HasKey(isolate, key3)");
        // Delete non existent key from non new hash table
        check!(
            !SmallOrderedHashSet::delete(isolate, set.deref(), TaggedObject::from_tagged_impl(key3.deref().base.base)),
            c"!SmallOrderedHashSet::Delete(isolate, *set, *key3)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_elements(), c"0 == set->NumberOfElements()");
        check_eq!(4, set.number_of_deleted_elements(), c"4 == set->NumberOfDeletedElements()");
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"!set->HasKey(isolate, key1)");
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"!set->HasKey(isolate, key2)");
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"!set->HasKey(isolate, key3)");
        // Delete non existent key from non empty hash table
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_direct_handle_smi(key1)).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"set->HasKey(isolate, key1)");
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"!set->HasKey(isolate, key2)");
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"!set->HasKey(isolate, key3)");
        check!(
            !SmallOrderedHashSet::delete(isolate, set.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"!SmallOrderedHashSet::Delete(isolate, *set, *key2)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_smi(key1)), c"set->HasKey(isolate, key1)");
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle(key2)), c"!set->HasKey(isolate, key2)");
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle_symbol(key3)), c"!set->HasKey(isolate, key3)");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DELETION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_set_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DELETION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedHashSetDeletion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1085)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1085), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1085), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedHashSetDeletionTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedHashSetDeletionTest>::new_ordered_hash_table_test_small_ordered_hash_set_deletion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashSetDeletionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DELETION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashSetDeletionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetDeletionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetDeletionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetDeletionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetDeletionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetDeletionTest),
    pub setup:
        unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetDeletionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashSetDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashSetDeletionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set = factory.new_ordered_hash_set();
        let key1 = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        set = OrderedHashSet::add_handle(isolate, set, DirectHandle::from_direct_handle_js_object(key1))
            .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref().base.base)
            ),
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        let key2 = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        copy_hash_code(
            DirectHandle::from_direct_handle_js_object(key1),
            DirectHandle::from_direct_handle_js_object(key2),
        );
        // We shouldn't be able to delete the key!
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::delete::<
                { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
                { OrderedHashSet::PREFIX_SIZE },
            >(isolate, set.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"!OrderedHashSet::Delete(isolate, *set, *key2)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref().base.base)
            ),
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_DELETION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_hash_set_duplicate_hash_code_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_DELETION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedHashSetDuplicateHashCodeDeletion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1204)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1204), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1204), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest>(TestFactoryImpl::<OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest>::new_ordered_hash_table_test_ordered_hash_set_duplicate_hash_code_deletion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_DELETION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set = factory.new_small_ordered_hash_set(SMALL_ORDERED_HASH_SET_MIN_CAPACITY, AllocationType::Young);
        let key1 = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::from_direct_handle_js_object(key1))
            .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_js_object(key1)), c"set->HasKey(isolate, key1)");
        let key2 = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_with_null_proto());
        copy_hash_code(
            DirectHandle::from_direct_handle_js_object(key1),
            DirectHandle::from_direct_handle_js_object(key2),
        );
        // We shouldn't be able to delete the key!
        check!(
            !SmallOrderedHashSet::delete(isolate, set.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"!SmallOrderedHashSet::Delete(isolate, *set, *key2)"
        );
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_hash_set(set));
        check_eq!(2, set.number_of_buckets(), c"2 == set->NumberOfBuckets()");
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check_eq!(0, set.number_of_deleted_elements(), c"0 == set->NumberOfDeletedElements()");
        check!(set.has_key(isolate, DirectHandle::from_direct_handle_js_object(key1)), c"set->HasKey(isolate, key1)");
        check!(!set.has_key(isolate, DirectHandle::from_direct_handle_js_object(key2)), c"!set->HasKey(isolate, key2)");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_DELETION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_set_duplicate_hash_code_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_DELETION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedHashSetDuplicateHashCodeDeletion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1231)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1231), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1231), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest>::new_ordered_hash_table_test_small_ordered_hash_set_duplicate_hash_code_deletion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_DELETION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashSetHandlerInsertionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedHashSetHandlerInsertionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashSetHandlerInsertionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::allocate(isolate, 4).to_handle_checked();
        verify(isolate, DirectHandle::from_handle(set));
        // Add a new key.
        let key1 = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key(
                isolate,
                set,
                Handle::from_handle_smi(key1)
            ),
            c"!OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        set = OrderedHashSetHandler::add(isolate, set, DirectHandle::from_handle_smi(key1)).to_handle_checked();
        verify(isolate, DirectHandle::from_handle(set));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key(
                isolate,
                set,
                Handle::from_handle_smi(key1)
            ),
            c"OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        // Add existing key.
        set = OrderedHashSetHandler::add(isolate, set, DirectHandle::from_handle_smi(key1)).to_handle_checked();
        verify(isolate, DirectHandle::from_handle(set));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key(
                isolate,
                set,
                Handle::from_handle_smi(key1)
            ),
            c"OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        check!(SmallOrderedHashSet::is(DirectHandle::from_handle(set)), c"SmallOrderedHashSet::Is(set)");
        for i in 0..1024i32 {
            let key_i = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(i), isolate);
            set = OrderedHashSetHandler::add(isolate, set, DirectHandle::from_direct_handle_smi(key_i))
                .to_handle_checked();
            verify(isolate, DirectHandle::from_handle(set));
            let mut j: i32 = 0;
            while j <= i {
                let key_j = Handle::<Smi>::with_object_smi(Smi::from_int(j), isolate);
                check!(
                    OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key(
                        isolate,
                        set,
                        Handle::from_handle_smi(key_j)
                    ),
                    c"OrderedHashSetHandler::HasKey(isolate, set, key_j)"
                );
                j += 1;
            }
        }
        check!(OrderedHashSet::is(DirectHandle::from_handle(set)), c"OrderedHashSet::Is(set)");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_HANDLER_INSERTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_hash_set_handler_insertion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_HANDLER_INSERTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedHashSetHandlerInsertion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1258)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1258), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1258), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedHashSetHandlerInsertionTest>(TestFactoryImpl::<OrderedHashTableTestOrderedHashSetHandlerInsertionTest>::new_ordered_hash_table_test_ordered_hash_set_handler_insertion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashSetHandlerInsertionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_HANDLER_INSERTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashSetHandlerInsertionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedHashSetHandlerInsertionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedHashSetHandlerInsertionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedHashSetHandlerInsertionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedHashSetHandlerInsertionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedHashSetHandlerInsertionTest),
    pub setup:
        unsafe fn(*mut OrderedHashTableTestOrderedHashSetHandlerInsertionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_HANDLER_INSERTION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashSetHandlerInsertionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedHashSetHandlerInsertionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashMapHandlerInsertionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedHashMapHandlerInsertionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashMapHandlerInsertionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::allocate(isolate, 4).to_handle_checked();
        verify(isolate, DirectHandle::from_handle(map));
        // Add a new key.
        let key1 = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        let value1 = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key(
                isolate,
                map,
                Handle::from_handle_smi(key1)
            ),
            c"!OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        map = OrderedHashMapHandler::add(
            isolate,
            map,
            DirectHandle::from_handle_smi(key1),
            DirectHandle::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::from_handle(map));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key(
                isolate,
                map,
                Handle::from_handle_smi(key1)
            ),
            c"OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        // Add existing key.
        map = OrderedHashMapHandler::add(
            isolate,
            map,
            DirectHandle::from_handle_smi(key1),
            DirectHandle::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::from_handle(map));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key(
                isolate,
                map,
                Handle::from_handle_smi(key1)
            ),
            c"OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        check!(SmallOrderedHashMap::is(DirectHandle::from_handle(map)), c"SmallOrderedHashMap::Is(map)");
        for i in 0..1024i32 {
            let key_i = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(i), isolate);
            let value_i = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(i), isolate);
            map = OrderedHashMapHandler::add(
                isolate,
                map,
                DirectHandle::from_direct_handle_smi(key_i),
                DirectHandle::from_direct_handle_smi(value_i),
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::from_handle(map));
            let mut j: i32 = 0;
            while j <= i {
                let key_j = Handle::<Smi>::with_object_smi(Smi::from_int(j), isolate);
                check!(
                    OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key(
                        isolate,
                        map,
                        Handle::from_handle_smi(key_j)
                    ),
                    c"OrderedHashMapHandler::HasKey(isolate, map, key_j)"
                );
                j += 1;
            }
        }
        check!(OrderedHashMap::is(DirectHandle::from_handle(map)), c"OrderedHashMap::Is(map)");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_HANDLER_INSERTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_hash_map_handler_insertion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_HANDLER_INSERTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedHashMapHandlerInsertion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1291)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1291), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1291), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedHashMapHandlerInsertionTest>(TestFactoryImpl::<OrderedHashTableTestOrderedHashMapHandlerInsertionTest>::new_ordered_hash_table_test_ordered_hash_map_handler_insertion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashMapHandlerInsertionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_HANDLER_INSERTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashMapHandlerInsertionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedHashMapHandlerInsertionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedHashMapHandlerInsertionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedHashMapHandlerInsertionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedHashMapHandlerInsertionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedHashMapHandlerInsertionTest),
    pub setup:
        unsafe fn(*mut OrderedHashTableTestOrderedHashMapHandlerInsertionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_HANDLER_INSERTION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashMapHandlerInsertionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedHashMapHandlerInsertionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashSetHandlerDeletionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedHashSetHandlerDeletionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashSetHandlerDeletionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::allocate(isolate, 4).to_handle_checked();
        verify(isolate, DirectHandle::from_handle(set));
        // Add a new key.
        let key1 = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key(
                isolate,
                set,
                Handle::from_handle_smi(key1)
            ),
            c"!OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        set = OrderedHashSetHandler::add(isolate, set, DirectHandle::from_handle_smi(key1)).to_handle_checked();
        verify(isolate, DirectHandle::from_handle(set));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key(
                isolate,
                set,
                Handle::from_handle_smi(key1)
            ),
            c"OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        // Add existing key.
        set = OrderedHashSetHandler::add(isolate, set, DirectHandle::from_handle_smi(key1)).to_handle_checked();
        verify(isolate, DirectHandle::from_handle(set));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key(
                isolate,
                set,
                Handle::from_handle_smi(key1)
            ),
            c"OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        check!(SmallOrderedHashSet::is(DirectHandle::from_handle(set)), c"SmallOrderedHashSet::Is(set)");
        // Remove a non-existing key.
        let key2 = Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate);
        OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::delete::<SmallOrderedHashSet, 0, 1>(
            isolate,
            set,
            DirectHandle::from_handle_smi(key2),
        );
        verify(isolate, DirectHandle::from_handle(set));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key(
                isolate,
                set,
                Handle::from_handle_smi(key1)
            ),
            c"OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        check!(
            !OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key(
                isolate,
                set,
                Handle::from_handle_smi(key2)
            ),
            c"!OrderedHashSetHandler::HasKey(isolate, set, key2)"
        );
        check!(SmallOrderedHashSet::is(DirectHandle::from_handle(set)), c"SmallOrderedHashSet::Is(set)");
        // Remove an existing key.
        OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::delete::<SmallOrderedHashSet, 0, 1>(
            isolate,
            set,
            DirectHandle::from_handle_smi(key1),
        );
        verify(isolate, DirectHandle::from_handle(set));
        check!(
            !OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key(
                isolate,
                set,
                Handle::from_handle_smi(key1)
            ),
            c"!OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        check!(SmallOrderedHashSet::is(DirectHandle::from_handle(set)), c"SmallOrderedHashSet::Is(set)");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_HANDLER_DELETION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_hash_set_handler_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_HANDLER_DELETION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedHashSetHandlerDeletion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1329)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1329), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1329), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedHashSetHandlerDeletionTest>(TestFactoryImpl::<OrderedHashTableTestOrderedHashSetHandlerDeletionTest>::new_ordered_hash_table_test_ordered_hash_set_handler_deletion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashSetHandlerDeletionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_HANDLER_DELETION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashSetHandlerDeletionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedHashSetHandlerDeletionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedHashSetHandlerDeletionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedHashSetHandlerDeletionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedHashSetHandlerDeletionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedHashSetHandlerDeletionTest),
    pub setup:
        unsafe fn(*mut OrderedHashTableTestOrderedHashSetHandlerDeletionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_HANDLER_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashSetHandlerDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedHashSetHandlerDeletionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashMapHandlerDeletionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedHashMapHandlerDeletionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashMapHandlerDeletionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::allocate(isolate, 4).to_handle_checked();
        verify(isolate, DirectHandle::from_handle(map));
        // Add a new key.
        let key1 = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        let value1 = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key(
                isolate,
                map,
                Handle::from_handle_smi(key1)
            ),
            c"!OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        map = OrderedHashMapHandler::add(
            isolate,
            map,
            DirectHandle::from_handle_smi(key1),
            DirectHandle::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::from_handle(map));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key(
                isolate,
                map,
                Handle::from_handle_smi(key1)
            ),
            c"OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        // Add existing key.
        map = OrderedHashMapHandler::add(
            isolate,
            map,
            DirectHandle::from_handle_smi(key1),
            DirectHandle::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::from_handle(map));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key(
                isolate,
                map,
                Handle::from_handle_smi(key1)
            ),
            c"OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        check!(SmallOrderedHashMap::is(DirectHandle::from_handle(map)), c"SmallOrderedHashMap::Is(map)");
        // Remove a non-existing key.
        let key2 = Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate);
        OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::delete::<SmallOrderedHashMap, 0, 2>(
            isolate,
            map,
            DirectHandle::from_handle_smi(key2),
        );
        verify(isolate, DirectHandle::from_handle(map));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key(
                isolate,
                map,
                Handle::from_handle_smi(key1)
            ),
            c"OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        check!(
            !OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key(
                isolate,
                map,
                Handle::from_handle_smi(key2)
            ),
            c"!OrderedHashMapHandler::HasKey(isolate, map, key2)"
        );
        check!(SmallOrderedHashMap::is(DirectHandle::from_handle(map)), c"SmallOrderedHashMap::Is(map)");
        // Remove an existing key.
        OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::delete::<SmallOrderedHashMap, 0, 2>(
            isolate,
            map,
            DirectHandle::from_handle_smi(key1),
        );
        verify(isolate, DirectHandle::from_handle(map));
        check!(
            !OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key(
                isolate,
                map,
                Handle::from_handle_smi(key1)
            ),
            c"!OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        check!(SmallOrderedHashMap::is(DirectHandle::from_handle(map)), c"SmallOrderedHashMap::Is(map)");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_HANDLER_DELETION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_hash_map_handler_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_HANDLER_DELETION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedHashMapHandlerDeletion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1365)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1365), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1365), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedHashMapHandlerDeletionTest>(TestFactoryImpl::<OrderedHashTableTestOrderedHashMapHandlerDeletionTest>::new_ordered_hash_table_test_ordered_hash_map_handler_deletion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedHashMapHandlerDeletionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_HANDLER_DELETION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashMapHandlerDeletionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedHashMapHandlerDeletionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedHashMapHandlerDeletionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedHashMapHandlerDeletionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedHashMapHandlerDeletionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedHashMapHandlerDeletionTest),
    pub setup:
        unsafe fn(*mut OrderedHashTableTestOrderedHashMapHandlerDeletionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_HANDLER_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashMapHandlerDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedHashMapHandlerDeletionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryInsertionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedNameDictionaryInsertionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionaryInsertionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::allocate(isolate, 2, AllocationType::Young).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(0, dict.number_of_elements(), c"0 == dict->NumberOfElements()");
        let key1 =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"foo")));
        let value =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"bar")));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle(key1),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(1, dict.number_of_elements(), c"1 == dict->NumberOfElements()");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(0),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let key2 = <DirectHandle<Symbol>>::from_handle(factory.new_symbol(AllocationType::Old));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle_symbol(key2),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(2, dict.number_of_elements(), c"2 == dict->NumberOfElements()");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(0),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(1),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_INSERTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_insertion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_INSERTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedNameDictionaryInsertion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1404)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1404), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1404), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedNameDictionaryInsertionTest>(TestFactoryImpl::<OrderedHashTableTestOrderedNameDictionaryInsertionTest>::new_ordered_hash_table_test_ordered_name_dictionary_insertion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionaryInsertionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_INSERTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryInsertionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryInsertionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryInsertionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryInsertionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryInsertionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryInsertionTest),
    pub setup:
        unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryInsertionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_INSERTION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionaryInsertionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionaryInsertionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryFindEntryTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedNameDictionaryFindEntryTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionaryFindEntryTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::allocate(isolate, 2, AllocationType::Young).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(0, dict.number_of_elements(), c"0 == dict->NumberOfElements()");
        let key1 =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"foo")));
        let value =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"bar")));
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle(key1),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(1, dict.number_of_elements(), c"1 == dict->NumberOfElements()");
        let mut entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base));
        let _cmp = cmp_eq_impl_lhs_internal_index(entry, InternalIndex::new(0));
        rt::check!(_cmp, v8_fatal, c"entry == InternalIndex(0)");
        check!(entry.is_found(), c"entry.is_found()");
        let key2 = <DirectHandle<Symbol>>::from_handle(factory.new_symbol(AllocationType::Old));
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle_symbol(key2),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(2, dict.number_of_elements(), c"2 == dict->NumberOfElements()");
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base));
        check!(entry.is_found(), c"entry.is_found()");
        let _cmp = cmp_eq_impl_lhs_internal_index(entry, InternalIndex::new(0));
        rt::check!(_cmp, v8_fatal, c"entry == InternalIndex(0)");
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base));
        check!(entry.is_found(), c"entry.is_found()");
        let _cmp = cmp_eq_impl_lhs_internal_index(entry, InternalIndex::new(1));
        rt::check!(_cmp, v8_fatal, c"entry == InternalIndex(1)");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_FIND_ENTRY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_find_entry_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_FIND_ENTRY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedNameDictionaryFindEntry".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1438)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1438), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1438), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedNameDictionaryFindEntryTest>(TestFactoryImpl::<OrderedHashTableTestOrderedNameDictionaryFindEntryTest>::new_ordered_hash_table_test_ordered_name_dictionary_find_entry_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionaryFindEntryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_FIND_ENTRY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryFindEntryTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryFindEntryTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryFindEntryTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryFindEntryTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryFindEntryTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryFindEntryTest),
    pub setup:
        unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryFindEntryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_FIND_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionaryFindEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionaryFindEntryTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::allocate(isolate, 2, AllocationType::Young).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(0, dict.number_of_elements(), c"0 == dict->NumberOfElements()");
        let key1 =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"foo")));
        let value =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"bar")));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle(key1),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(1, dict.number_of_elements(), c"1 == dict->NumberOfElements()");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(0),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let mut entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base));
        let mut found = DirectHandle::<Object, Handle<Object>>::with_object_object(dict.value_at(entry), isolate);
        let _cmp = cmp_eq_impl_object(found.deref_object(), value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *value");
        // Change the value
        let other_value =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"baz")));
        dict.value_at_put(entry, TaggedObject::from_tagged_impl(other_value.deref().base.base));
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base));
        found = direct_handle_tagged::<Object, _, Handle<Object>>(dict.value_at(entry), isolate);
        let _cmp = cmp_eq_impl_object(found.deref_object(), other_value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *other_value");
        let key2 = <DirectHandle<Symbol>>::from_handle(factory.new_symbol(AllocationType::Old));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle_symbol(key2),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(2, dict.number_of_elements(), c"2 == dict->NumberOfElements()");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(0),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(1),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base));
        found = direct_handle_tagged::<Object, _, Handle<Object>>(dict.value_at(entry), isolate);
        let _cmp = cmp_eq_impl_object(found.deref_object(), other_value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *other_value");
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base));
        found = direct_handle_tagged::<Object, _, Handle<Object>>(dict.value_at(entry), isolate);
        let _cmp = cmp_eq_impl_object(found.deref_object(), value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *value");
        // Change the value
        dict.value_at_put(entry, TaggedObject::from_tagged_impl(other_value.deref().base.base));
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base));
        found = direct_handle_tagged::<Object, _, Handle<Object>>(dict.value_at(entry), isolate);
        let _cmp = cmp_eq_impl_object(found.deref_object(), other_value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *other_value");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_VALUE_AT_AND_VALUE_AT_PUT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_value_at_and_value_at_put_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_VALUE_AT_AND_VALUE_AT_PUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedNameDictionaryValueAtAndValueAtPut".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1478)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1478), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1478), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest>(TestFactoryImpl::<OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest>::new_ordered_hash_table_test_ordered_name_dictionary_value_at_and_value_at_put_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_VALUE_AT_AND_VALUE_AT_PUT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_VALUE_AT_AND_VALUE_AT_PUT_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::allocate(isolate, 2, AllocationType::Young).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(0, dict.number_of_elements(), c"0 == dict->NumberOfElements()");
        let key1 =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"foo")));
        let value =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"bar")));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle(key1),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(1, dict.number_of_elements(), c"1 == dict->NumberOfElements()");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(0),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let mut entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base));
        let mut found = dict.details_at(entry);
        let _cmp = cmp_eq_impl_smi_smi(PropertyDetails::empty(PropertyCellType::NO_CELL).as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"PropertyDetails::Empty().AsSmi() == found.AsSmi()");
        let other = PropertyDetails::with_kind(PropertyKind::Accessor, READ_ONLY, PropertyCellType::NO_CELL, 0);
        dict.details_at_put(entry, other);
        found = dict.details_at(entry);
        let _cmp = cmp_ne_impl_smi(PropertyDetails::empty(PropertyCellType::NO_CELL).as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = cmp_eq_impl_smi_smi(other.as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"other.AsSmi() == found.AsSmi()");
        let key2 = <DirectHandle<Symbol>>::from_handle(factory.new_symbol(AllocationType::Old));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle_symbol(key2),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(2, dict.number_of_elements(), c"2 == dict->NumberOfElements()");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(0),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(1),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base));
        found = dict.details_at(entry);
        let _cmp = cmp_eq_impl_smi_smi(other.as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"other.AsSmi() == found.AsSmi()");
        let _cmp = cmp_ne_impl_smi(PropertyDetails::empty(PropertyCellType::NO_CELL).as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base));
        dict.details_at_put(entry, other);
        found = dict.details_at(entry);
        let _cmp = cmp_ne_impl_smi(PropertyDetails::empty(PropertyCellType::NO_CELL).as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = cmp_eq_impl_smi_smi(other.as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"other.AsSmi() == found.AsSmi()");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_DETAILS_AT_AND_DETAILS_AT_PUT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_details_at_and_details_at_put_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_DETAILS_AT_AND_DETAILS_AT_PUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedNameDictionaryDetailsAtAndDetailsAtPut".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1539)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1539), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1539), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest>(TestFactoryImpl::<OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest>::new_ordered_hash_table_test_ordered_name_dictionary_details_at_and_details_at_put_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_DETAILS_AT_AND_DETAILS_AT_PUT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_DETAILS_AT_AND_DETAILS_AT_PUT_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            factory.new_small_ordered_name_dictionary(SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(0, dict.number_of_elements(), c"0 == dict->NumberOfElements()");
        let key1 =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"foo")));
        let value =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"bar")));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle(key1),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(1, dict.number_of_elements(), c"1 == dict->NumberOfElements()");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(0),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let key2 = <DirectHandle<Symbol>>::from_handle(factory.new_symbol(AllocationType::Old));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle_symbol(key2),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(2, dict.number_of_elements(), c"2 == dict->NumberOfElements()");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(0),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(1),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_INSERTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_small_ordered_name_dictionary_insertion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_INSERTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedNameDictionaryInsertion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1596)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1596), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1596), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryInsertionTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest>::new_ordered_hash_table_test_small_ordered_name_dictionary_insertion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_INSERTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryInsertionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_INSERTION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedNameDictionaryInsertionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedNameDictionaryInsertionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            factory.new_small_ordered_name_dictionary(SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        let value =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"bar")));
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        rt::local!(buf, [i8; 10]);
        for i in 0..SmallOrderedHashTable::MAX_CAPACITY {
            check_lt!(
                0,
                rt::snprintf(buf.cast::<i8>(), rt::len(buf), c"foo%d".p(), rt::va!(i)),
                c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)"
            );
            let key = <DirectHandle<String>>::from_handle(
                isolate.factory().internalize_utf8_string(string_view::from_value(buf.cast())),
            );
            dict = SmallOrderedNameDictionary::add(
                isolate,
                dict,
                DirectHandle::from_direct_handle(key),
                DirectHandle::from_direct_handle(value),
                details,
            )
            .to_handle_checked();
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        }
        check_eq!(SmallOrderedHashTable::MAX_CAPACITY / SmallOrderedHashTable::LOAD_FACTOR, dict.number_of_buckets(), c"SmallOrderedNameDictionary::kMaxCapacity / SmallOrderedNameDictionary::kLoadFactor == dict->NumberOfBuckets()");
        let _cmp = SmallOrderedHashTable::MAX_CAPACITY == dict.number_of_elements();
        rt::check!(_cmp, v8_fatal, c"SmallOrderedNameDictionary::kMaxCapacity == dict->NumberOfElements()");
        // This should overflow and fail.
        check!(
            SmallOrderedNameDictionary::add(
                isolate,
                dict,
                DirectHandle::from_direct_handle(value),
                DirectHandle::from_direct_handle(value),
                details
            )
            .is_null(),
            c"SmallOrderedNameDictionary::Add(isolate, dict, value, value, details) .is_null()"
        );
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_INSERTION_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_small_ordered_name_dictionary_insertion_max_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_INSERTION_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedNameDictionaryInsertionMax".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1629)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1629), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1629), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest>::new_ordered_hash_table_test_small_ordered_name_dictionary_insertion_max_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_INSERTION_MAX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_INSERTION_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            factory.new_small_ordered_name_dictionary(SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(0, dict.number_of_elements(), c"0 == dict->NumberOfElements()");
        let key1 =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"foo")));
        let value =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"bar")));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle(key1),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(1, dict.number_of_elements(), c"1 == dict->NumberOfElements()");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(0),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base));
        check!(entry.is_found(), c"entry.is_found()");
        let key2 = <DirectHandle<Symbol>>::from_handle(factory.new_symbol(AllocationType::Old));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle_symbol(key2),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(2, dict.number_of_elements(), c"2 == dict->NumberOfElements()");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(0),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(1),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_FIND_ENTRY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_small_ordered_name_dictionary_find_entry_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_FIND_ENTRY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedNameDictionaryFindEntry".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1657)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1657), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1657), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest>::new_ordered_hash_table_test_small_ordered_name_dictionary_find_entry_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_FIND_ENTRY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_FIND_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            factory.new_small_ordered_name_dictionary(SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(0, dict.number_of_elements(), c"0 == dict->NumberOfElements()");
        let key1 =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"foo")));
        let value =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"bar")));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle(key1),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(1, dict.number_of_elements(), c"1 == dict->NumberOfElements()");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(0),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let mut entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base));
        let mut found = DirectHandle::<Object, Handle<Object>>::with_object_object(dict.value_at(entry), isolate);
        let _cmp = cmp_eq_impl_object(found.deref_object(), value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *value");
        // Change the value
        let other_value =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"baz")));
        dict.value_at_put(entry, TaggedObject::from_tagged_impl(other_value.deref().base.base));
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base));
        found = direct_handle_tagged::<Object, _, Handle<Object>>(dict.value_at(entry), isolate);
        let _cmp = cmp_eq_impl_object(found.deref_object(), other_value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *other_value");
        let key2 = <DirectHandle<Symbol>>::from_handle(factory.new_symbol(AllocationType::Old));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle_symbol(key2),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(2, dict.number_of_elements(), c"2 == dict->NumberOfElements()");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(0),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(1),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base));
        found = direct_handle_tagged::<Object, _, Handle<Object>>(dict.value_at(entry), isolate);
        let _cmp = cmp_eq_impl_object(found.deref_object(), other_value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *other_value");
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base));
        found = direct_handle_tagged::<Object, _, Handle<Object>>(dict.value_at(entry), isolate);
        let _cmp = cmp_eq_impl_object(found.deref_object(), value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *value");
        // Change the value
        dict.value_at_put(entry, TaggedObject::from_tagged_impl(other_value.deref().base.base));
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base));
        found = direct_handle_tagged::<Object, _, Handle<Object>>(dict.value_at(entry), isolate);
        let _cmp = cmp_eq_impl_object(found.deref_object(), other_value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *other_value");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_VALUE_AT_AND_VALUE_AT_PUT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_small_ordered_name_dictionary_value_at_and_value_at_put_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_VALUE_AT_AND_VALUE_AT_PUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedNameDictionaryValueAtAndValueAtPut".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1695)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1695), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1695), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest>::new_ordered_hash_table_test_small_ordered_name_dictionary_value_at_and_value_at_put_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_VALUE_AT_AND_VALUE_AT_PUT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_VALUE_AT_AND_VALUE_AT_PUT_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            factory.new_small_ordered_name_dictionary(SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(0, dict.number_of_elements(), c"0 == dict->NumberOfElements()");
        let key1 =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"foo")));
        let value =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"bar")));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle(key1),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(1, dict.number_of_elements(), c"1 == dict->NumberOfElements()");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(0),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let mut entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base));
        let mut found = dict.details_at(entry);
        let _cmp = cmp_eq_impl_smi_smi(PropertyDetails::empty(PropertyCellType::NO_CELL).as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"PropertyDetails::Empty().AsSmi() == found.AsSmi()");
        let other = PropertyDetails::with_kind(PropertyKind::Accessor, READ_ONLY, PropertyCellType::NO_CELL, 0);
        dict.details_at_put(entry, other);
        found = dict.details_at(entry);
        let _cmp = cmp_ne_impl_smi(PropertyDetails::empty(PropertyCellType::NO_CELL).as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = cmp_eq_impl_smi_smi(other.as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"other.AsSmi() == found.AsSmi()");
        let key2 = <DirectHandle<Symbol>>::from_handle(factory.new_symbol(AllocationType::Old));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle_symbol(key2),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(2, dict.number_of_elements(), c"2 == dict->NumberOfElements()");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(0),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = cmp_eq_impl_lhs_internal_index(
            InternalIndex::new(1),
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base));
        found = dict.details_at(entry);
        let _cmp = cmp_ne_impl_smi(PropertyDetails::empty(PropertyCellType::NO_CELL).as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = cmp_eq_impl_smi_smi(other.as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"other.AsSmi() == found.AsSmi()");
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key2.deref().base.base));
        dict.details_at_put(entry, other);
        found = dict.details_at(entry);
        let _cmp = cmp_ne_impl_smi(PropertyDetails::empty(PropertyCellType::NO_CELL).as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = cmp_eq_impl_smi_smi(other.as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"other.AsSmi() == found.AsSmi()");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_DETAILS_AT_AND_DETAILS_AT_PUT_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_small_ordered_name_dictionary_details_at_and_details_at_put_test_test_info()
{
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_DETAILS_AT_AND_DETAILS_AT_PUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1757)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1757), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1757), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest>::new_ordered_hash_table_test_small_ordered_name_dictionary_details_at_and_details_at_put_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_DETAILS_AT_AND_DETAILS_AT_PUT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_DETAILS_AT_AND_DETAILS_AT_PUT_TEST_VTABLE: rt::Const<
    (rt::VTable<OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            factory.new_small_ordered_name_dictionary(SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        let value =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"bar")));
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        let _cmp = PropertyArray::NO_HASH_SENTINEL == dict.hash();
        rt::check!(_cmp, v8_fatal, c"PropertyArray::kNoHashSentinel == dict->Hash()");
        dict.set_hash(100);
        check_eq!(100, dict.hash(), c"100 == dict->Hash()");
        rt::local!(buf, [i8; 10]);
        for i in 0..SmallOrderedHashTable::MAX_CAPACITY {
            check_lt!(
                0,
                rt::snprintf(buf.cast::<i8>(), rt::len(buf), c"foo%d".p(), rt::va!(i)),
                c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)"
            );
            let key = <DirectHandle<String>>::from_handle(
                isolate.factory().internalize_utf8_string(string_view::from_value(buf.cast())),
            );
            dict = SmallOrderedNameDictionary::add(
                isolate,
                dict,
                DirectHandle::from_direct_handle(key),
                DirectHandle::from_direct_handle(value),
                details,
            )
            .to_handle_checked();
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
            check_eq!(100, dict.hash(), c"100 == dict->Hash()");
        }
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_SET_AND_MIGRATE_HASH_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_small_ordered_name_dictionary_set_and_migrate_hash_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_SET_AND_MIGRATE_HASH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedNameDictionarySetAndMigrateHash".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1814)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1814), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1814), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest>::new_ordered_hash_table_test_small_ordered_name_dictionary_set_and_migrate_hash_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_SET_AND_MIGRATE_HASH_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_SET_AND_MIGRATE_HASH_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::allocate(isolate, 2, AllocationType::Young).to_handle_checked();
        let value =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"bar")));
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        let _cmp = PropertyArray::NO_HASH_SENTINEL == dict.hash();
        rt::check!(_cmp, v8_fatal, c"PropertyArray::kNoHashSentinel == dict->Hash()");
        dict.set_hash(100);
        check_eq!(100, dict.hash(), c"100 == dict->Hash()");
        rt::local!(buf, [i8; 10]);
        let mut i: i32 = 0;
        while i <= 1024 {
            check_lt!(
                0,
                rt::snprintf(buf.cast::<i8>(), rt::len(buf), c"foo%d".p(), rt::va!(i)),
                c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)"
            );
            let key = <DirectHandle<String>>::from_handle(
                isolate.factory().internalize_utf8_string(string_view::from_value(buf.cast())),
            );
            dict = OrderedNameDictionary::add(
                isolate,
                dict,
                DirectHandle::from_direct_handle(key),
                DirectHandle::from_direct_handle(value),
                details,
            )
            .to_handle_checked();
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
            check_eq!(100, dict.hash(), c"100 == dict->Hash()");
            i += 1;
        }
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_SET_AND_MIGRATE_HASH_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_set_and_migrate_hash_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_SET_AND_MIGRATE_HASH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedNameDictionarySetAndMigrateHash".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1838)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1838), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1838), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest>(TestFactoryImpl::<OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest>::new_ordered_hash_table_test_ordered_name_dictionary_set_and_migrate_hash_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_SET_AND_MIGRATE_HASH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_SET_AND_MIGRATE_HASH_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut table = OrderedHashTableHandler::<SmallOrderedNameDictionary, OrderedNameDictionary>::allocate_small_ordered_name_dictionary(isolate, 4).to_handle_checked();
        check!(is_small_ordered_name_dictionary(table.deref_heap_object()), c"IsSmallOrderedNameDictionary(*table)");
        verify(isolate, DirectHandle::from_handle(table));
        // Add a new key.
        let value =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"bar")));
        let mut key =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"foo")));
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        table = OrderedNameDictionaryHandler::add(
            isolate,
            table,
            DirectHandle::from_direct_handle(key),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        // DCHECK(is_unique_name(*key));
        verify(isolate, DirectHandle::from_handle(table));
        check!(is_small_ordered_name_dictionary(table.deref_heap_object()), c"IsSmallOrderedNameDictionary(*table)");
        check!(
            OrderedNameDictionaryHandler::find_entry(
                isolate,
                table.deref_heap_object(),
                Tagged::from_tagged(key.deref())
            )
            .is_found(),
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key) .is_found()"
        );
        rt::local!(buf, [i8; 10]);
        for i in 0..1024i32 {
            check_lt!(
                0,
                rt::snprintf(buf.cast::<i8>(), rt::len(buf), c"foo%d".p(), rt::va!(i)),
                c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)"
            );
            key = <DirectHandle<String>>::from_handle(
                isolate.factory().internalize_utf8_string(string_view::from_value(buf.cast())),
            );
            table = OrderedNameDictionaryHandler::add(
                isolate,
                table,
                DirectHandle::from_direct_handle(key),
                DirectHandle::from_direct_handle(value),
                details,
            )
            .to_handle_checked();
            // DCHECK(is_unique_name(*key));
            verify(isolate, DirectHandle::from_handle(table));
            let mut j: i32 = 0;
            while j <= i {
                check_lt!(
                    0,
                    rt::snprintf(buf.cast::<i8>(), rt::len(buf), c"foo%d".p(), rt::va!(j)),
                    c"0 < snprintf(buf, sizeof(buf), \"foo%d\", j)"
                );
                let key_j = <DirectHandle<Name>>::from_handle_string(
                    isolate.factory().internalize_utf8_string(string_view::from_value(buf.cast())),
                );
                check!(
                    OrderedNameDictionaryHandler::find_entry(isolate, table.deref_heap_object(), key_j.deref())
                        .is_found(),
                    c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key_j) .is_found()"
                );
                j += 1;
            }
            for j in i + 1..1024 {
                check_lt!(
                    0,
                    rt::snprintf(buf.cast::<i8>(), rt::len(buf), c"foo%d".p(), rt::va!(j)),
                    c"0 < snprintf(buf, sizeof(buf), \"foo%d\", j)"
                );
                let key_j = <DirectHandle<Name>>::from_handle_string(
                    isolate.factory().internalize_utf8_string(string_view::from_value(buf.cast())),
                );
                check!(
                    OrderedNameDictionaryHandler::find_entry(isolate, table.deref_heap_object(), key_j.deref())
                        .is_not_found(),
                    c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key_j) .is_not_found()"
                );
            }
        }
        check!(is_ordered_name_dictionary(table.deref_heap_object()), c"IsOrderedNameDictionary(*table)");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_HANDLER_INSERTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_handler_insertion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_HANDLER_INSERTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedNameDictionaryHandlerInsertion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1861)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1861), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1861), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest>(TestFactoryImpl::<OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest>::new_ordered_hash_table_test_ordered_name_dictionary_handler_insertion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_HANDLER_INSERTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_HANDLER_INSERTION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut table = OrderedHashTableHandler::<SmallOrderedNameDictionary, OrderedNameDictionary>::allocate_small_ordered_name_dictionary(isolate, 4).to_handle_checked();
        check!(is_small_ordered_name_dictionary(table.deref_heap_object()), c"IsSmallOrderedNameDictionary(*table)");
        verify(isolate, DirectHandle::from_handle(table));
        // Add a new key.
        let value =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"bar")));
        let key =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"foo")));
        let key2 =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"foo2")));
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        table = OrderedNameDictionaryHandler::add(
            isolate,
            table,
            DirectHandle::from_direct_handle(key),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        // DCHECK(is_unique_name(*key));
        verify(isolate, DirectHandle::from_handle(table));
        check!(is_small_ordered_name_dictionary(table.deref_heap_object()), c"IsSmallOrderedNameDictionary(*table)");
        check!(
            OrderedNameDictionaryHandler::find_entry(
                isolate,
                table.deref_heap_object(),
                Tagged::from_tagged(key.deref())
            )
            .is_found(),
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key) .is_found()"
        );
        // Remove a non-existing key.
        OrderedHashTableHandler::<SmallOrderedNameDictionary, OrderedNameDictionary>::delete::<
            SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            { SmallOrderedNameDictionary::ENTRY_SIZE },
            3,
        >(isolate, table, DirectHandle::from_direct_handle(key2));
        verify(isolate, DirectHandle::from_handle(table));
        check!(is_small_ordered_name_dictionary(table.deref_heap_object()), c"IsSmallOrderedNameDictionary(*table)");
        check!(
            OrderedNameDictionaryHandler::find_entry(
                isolate,
                table.deref_heap_object(),
                Tagged::from_tagged(key2.deref())
            )
            .is_not_found(),
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key2) .is_not_found()"
        );
        check!(
            OrderedNameDictionaryHandler::find_entry(
                isolate,
                table.deref_heap_object(),
                Tagged::from_tagged(key.deref())
            )
            .is_found(),
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key) .is_found()"
        );
        // Remove an existing key.
        OrderedHashTableHandler::<SmallOrderedNameDictionary, OrderedNameDictionary>::delete::<
            SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            { SmallOrderedNameDictionary::ENTRY_SIZE },
            3,
        >(isolate, table, DirectHandle::from_direct_handle(key));
        verify(isolate, DirectHandle::from_handle(table));
        check!(is_small_ordered_name_dictionary(table.deref_heap_object()), c"IsSmallOrderedNameDictionary(*table)");
        check!(
            OrderedNameDictionaryHandler::find_entry(
                isolate,
                table.deref_heap_object(),
                Tagged::from_tagged(key.deref())
            )
            .is_not_found(),
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key) .is_not_found()"
        );
        check!(is_small_ordered_name_dictionary(table.deref_heap_object()), c"IsSmallOrderedNameDictionary(*table)");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_HANDLER_DELETION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_handler_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_HANDLER_DELETION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedNameDictionaryHandlerDeletion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1911)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1911), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1911), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest>(TestFactoryImpl::<OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest>::new_ordered_hash_table_test_ordered_name_dictionary_handler_deletion_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_HANDLER_DELETION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_HANDLER_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionarySetEntryTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedNameDictionarySetEntryTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionarySetEntryTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::allocate(isolate, 2, AllocationType::Young).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(0, dict.number_of_elements(), c"0 == dict->NumberOfElements()");
        check_eq!(0, dict.number_of_deleted_elements(), c"0 == dict->NumberOfDeletedElements()");
        let key = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"foo")));
        let value = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"bar")));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle(key),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(1, dict.number_of_elements(), c"1 == dict->NumberOfElements()");
        let mut entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key.deref().base.base));
        let _cmp = cmp_eq_impl_lhs_internal_index(InternalIndex::new(0), entry);
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == entry");
        let mut found = DirectHandle::<Object, Handle<Object>>::with_object_object(dict.value_at(entry), isolate);
        let _cmp = cmp_eq_impl_object(found.deref_object(), value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *value");
        // Change the value
        let other_value =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"baz")));
        let other_details = PropertyDetails::with_kind(PropertyKind::Accessor, READ_ONLY, PropertyCellType::NO_CELL, 0);
        dict.set_entry(
            entry,
            TaggedObject::from_tagged_impl(key.deref().base.base),
            TaggedObject::from_tagged_impl(other_value.deref().base.base),
            other_details,
        );
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key.deref().base.base));
        let _cmp = cmp_eq_impl_lhs_internal_index(InternalIndex::new(0), entry);
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == entry");
        found = direct_handle_tagged::<Object, _, Handle<Object>>(dict.value_at(entry), isolate);
        let _cmp = cmp_eq_impl_object(found.deref_object(), other_value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *other_value");
        found = direct_handle_tagged::<Object, _, Handle<Object>>(dict.key_at(entry), isolate);
        let _cmp = cmp_eq_impl_object(found.deref_object(), key.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *key");
        let found_details = dict.details_at(entry);
        let _cmp = cmp_eq_impl_smi_smi(found_details.as_smi(), other_details.as_smi());
        rt::check!(_cmp, v8_fatal, c"found_details.AsSmi() == other_details.AsSmi()");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_SET_ENTRY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_set_entry_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_SET_ENTRY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedNameDictionarySetEntry".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1953)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1953), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1953), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedNameDictionarySetEntryTest>(TestFactoryImpl::<OrderedHashTableTestOrderedNameDictionarySetEntryTest>::new_ordered_hash_table_test_ordered_name_dictionary_set_entry_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionarySetEntryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_SET_ENTRY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionarySetEntryTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionarySetEntryTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionarySetEntryTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionarySetEntryTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionarySetEntryTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionarySetEntryTest),
    pub setup:
        unsafe fn(*mut OrderedHashTableTestOrderedNameDictionarySetEntryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_SET_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionarySetEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionarySetEntryTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            factory.new_small_ordered_name_dictionary(SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(0, dict.number_of_elements(), c"0 == dict->NumberOfElements()");
        let key = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"foo")));
        let value = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"bar")));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle(key),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(1, dict.number_of_elements(), c"1 == dict->NumberOfElements()");
        check_eq!(0, dict.number_of_deleted_elements(), c"0 == dict->NumberOfDeletedElements()");
        let mut entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key.deref().base.base));
        let _cmp = cmp_eq_impl_lhs_internal_index(InternalIndex::new(0), entry);
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == entry");
        let mut found = DirectHandle::<Object, Handle<Object>>::with_object_object(dict.value_at(entry), isolate);
        let _cmp = cmp_eq_impl_object(found.deref_object(), value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *value");
        // Change the value
        let other_value = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"baz")));
        let other_details = PropertyDetails::with_kind(PropertyKind::Accessor, READ_ONLY, PropertyCellType::NO_CELL, 0);
        dict.set_entry(
            entry,
            TaggedObject::from_tagged_impl(key.deref().base.base),
            TaggedObject::from_tagged_impl(other_value.deref().base.base),
            other_details,
        );
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key.deref().base.base));
        let _cmp = cmp_eq_impl_lhs_internal_index(InternalIndex::new(0), entry);
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == entry");
        found = direct_handle_tagged::<Object, _, Handle<Object>>(dict.value_at(entry), isolate);
        let _cmp = cmp_eq_impl_object(found.deref_object(), other_value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *other_value");
        found = direct_handle_tagged::<Object, _, Handle<Object>>(dict.key_at::<{ SmallOrderedNameDictionary::ENTRY_SIZE }, { SmallOrderedNameDictionary::PREFIX_SIZE }, { SmallOrderedNameDictionary::KEY_INDEX }>(entry), isolate);
        let _cmp = cmp_eq_impl_object(found.deref_object(), key.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *key");
        let found_details = dict.details_at(entry);
        let _cmp = cmp_eq_impl_smi_smi(found_details.as_smi(), other_details.as_smi());
        rt::check!(_cmp, v8_fatal, c"found_details.AsSmi() == other_details.AsSmi()");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_SET_ENTRY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_small_ordered_name_dictionary_set_entry_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_SET_ENTRY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedNameDictionarySetEntry".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1997)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1997), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 1997), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedNameDictionarySetEntryTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest>::new_ordered_hash_table_test_small_ordered_name_dictionary_set_entry_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_SET_ENTRY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionarySetEntryTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_SET_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedNameDictionarySetEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedNameDictionarySetEntryTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::allocate(isolate, 2, AllocationType::Young).to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(0, dict.number_of_elements(), c"0 == dict->NumberOfElements()");
        let mut key = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"foo")));
        let value = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"bar")));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle(key),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(1, dict.number_of_elements(), c"1 == dict->NumberOfElements()");
        check_eq!(0, dict.number_of_deleted_elements(), c"0 == dict->NumberOfDeletedElements()");
        let mut entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key.deref().base.base));
        let _cmp = cmp_eq_impl_lhs_internal_index(InternalIndex::new(0), entry);
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == entry");
        dict = OrderedNameDictionary::delete_entry(isolate, dict, entry);
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key.deref().base.base));
        check!(entry.is_not_found(), c"entry.is_not_found()");
        check_eq!(0, dict.number_of_elements(), c"0 == dict->NumberOfElements()");
        rt::local!(buf, [i8; 10]);
        // Make sure we grow at least once.
        check_lt!(
            OrderedNameDictionaryHandler::capacity(dict.deref().base),
            100,
            c"OrderedNameDictionaryHandler::Capacity(*dict) < 100"
        );
        for i in 0..100i32 {
            check_lt!(
                0,
                rt::snprintf(buf.cast::<i8>(), rt::len(buf), c"foo%d".p(), rt::va!(i)),
                c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)"
            );
            key = <DirectHandle<String>>::from_handle(
                factory.internalize_utf8_string(string_view::from_value(buf.cast())),
            );
            dict = OrderedNameDictionary::add(
                isolate,
                dict,
                DirectHandle::from_direct_handle(key),
                DirectHandle::from_direct_handle(value),
                details,
            )
            .to_handle_checked();
            // DCHECK(is_unique_name(*key));
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
        }
        check_eq!(100, dict.number_of_elements(), c"100 == dict->NumberOfElements()");
        // Initial dictionary has grown.
        check_eq!(0, dict.number_of_deleted_elements(), c"0 == dict->NumberOfDeletedElements()");
        for i in 0..100i32 {
            check_lt!(
                0,
                rt::snprintf(buf.cast::<i8>(), rt::len(buf), c"foo%d".p(), rt::va!(i)),
                c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)"
            );
            key = <DirectHandle<String>>::from_handle(
                factory.internalize_utf8_string(string_view::from_value(buf.cast())),
            );
            entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key.deref().base.base));
            dict = OrderedNameDictionary::delete_entry(isolate, dict, entry);
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(dict));
            entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key.deref().base.base));
            check!(entry.is_not_found(), c"entry.is_not_found()");
        }
        check_eq!(0, dict.number_of_elements(), c"0 == dict->NumberOfElements()");
        // Dictionary shrunk again.
        check_eq!(0, dict.number_of_deleted_elements(), c"0 == dict->NumberOfDeletedElements()");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_DELETE_ENTRY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_delete_entry_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_DELETE_ENTRY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"OrderedNameDictionaryDeleteEntry".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2040)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 2040), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 2040), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestOrderedNameDictionaryDeleteEntryTest>(TestFactoryImpl::<OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest>::new_ordered_hash_table_test_ordered_name_dictionary_delete_entry_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_DELETE_ENTRY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryDeleteEntryTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest),
    pub setup:
        unsafe fn(*mut OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_DELETE_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionaryDeleteEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionaryDeleteEntryTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            factory.new_small_ordered_name_dictionary(SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(0, dict.number_of_elements(), c"0 == dict->NumberOfElements()");
        let mut key = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"foo")));
        let value = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"bar")));
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle(key),
            DirectHandle::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(2, dict.number_of_buckets(), c"2 == dict->NumberOfBuckets()");
        check_eq!(1, dict.number_of_elements(), c"1 == dict->NumberOfElements()");
        check_eq!(0, dict.number_of_deleted_elements(), c"0 == dict->NumberOfDeletedElements()");
        let mut entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key.deref().base.base));
        let _cmp = cmp_eq_impl_lhs_internal_index(InternalIndex::new(0), entry);
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == entry");
        dict = SmallOrderedNameDictionary::delete_entry(isolate, dict, entry);
        entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key.deref().base.base));
        check!(entry.is_not_found(), c"entry.is_not_found()");
        rt::local!(buf, [i8; 10]);
        // Make sure we grow at least once.
        let _cmp = dict.capacity() < SmallOrderedHashTable::MAX_CAPACITY;
        rt::check!(_cmp, v8_fatal, c"dict->Capacity() < SmallOrderedNameDictionary::kMaxCapacity");
        for i in 0..SmallOrderedHashTable::MAX_CAPACITY {
            check_lt!(
                0,
                rt::snprintf(buf.cast::<i8>(), rt::len(buf), c"foo%d".p(), rt::va!(i)),
                c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)"
            );
            key = <DirectHandle<String>>::from_handle(
                factory.internalize_utf8_string(string_view::from_value(buf.cast())),
            );
            dict = SmallOrderedNameDictionary::add(
                isolate,
                dict,
                DirectHandle::from_direct_handle(key),
                DirectHandle::from_direct_handle(value),
                details,
            )
            .to_handle_checked();
            // DCHECK(is_unique_name(*key));
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
        }
        let _cmp = SmallOrderedHashTable::MAX_CAPACITY == dict.number_of_elements();
        rt::check!(_cmp, v8_fatal, c"SmallOrderedNameDictionary::kMaxCapacity == dict->NumberOfElements()");
        // Dictionary has grown.
        check_eq!(0, dict.number_of_deleted_elements(), c"0 == dict->NumberOfDeletedElements()");
        for i in 0..SmallOrderedHashTable::MAX_CAPACITY {
            check_lt!(
                0,
                rt::snprintf(buf.cast::<i8>(), rt::len(buf), c"foo%d".p(), rt::va!(i)),
                c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)"
            );
            key = <DirectHandle<String>>::from_handle(
                factory.internalize_utf8_string(string_view::from_value(buf.cast())),
            );
            entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key.deref().base.base));
            dict = SmallOrderedNameDictionary::delete_entry(isolate, dict, entry);
            verify(isolate, <DirectHandle<HeapObject>>::from_handle_small_ordered_name_dictionary(dict));
            entry = dict.find_entry(isolate, TaggedObject::from_tagged_impl(key.deref().base.base));
            check!(entry.is_not_found(), c"entry.is_not_found()");
        }
        check_eq!(0, dict.number_of_elements(), c"0 == dict->NumberOfElements()");
        // Dictionary shrunk.
        check_eq!(0, dict.number_of_deleted_elements(), c"0 == dict->NumberOfDeletedElements()");
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_DELETE_ENTRY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_small_ordered_name_dictionary_delete_entry_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_DELETE_ENTRY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallOrderedNameDictionaryDeleteEntry".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2101)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 2101), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 2101), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest>(TestFactoryImpl::<OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest>::new_ordered_hash_table_test_small_ordered_name_dictionary_delete_entry_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_DELETE_ENTRY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest),
    pub setup: unsafe fn(
        *mut OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_DELETE_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestZeroSizeOrderedHashMapTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestZeroSizeOrderedHashMapTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestZeroSizeOrderedHashMapTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let ro_roots = ReadOnlyRoots::from_isolate(isolate);
        let key1 = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), isolate);
        let value1 = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), isolate);
        let empty = Handle_2::with_object(Tagged::from_tagged_read_only(ro_roots.empty_ordered_hash_map()), isolate);
        let mut map = empty;
        check_eq!(0, map.number_of_buckets(), c"0 == map->NumberOfBuckets()");
        check_eq!(0, map.number_of_elements(), c"0 == map->NumberOfElements()");
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        test_empty_ordered_hash_table_ordered_hash_map(isolate, factory, map);
        let mut map = empty;
        map = OrderedHashTable::<OrderedHashMap, 2>::ensure_capacity_for_adding(isolate, map).to_handle_checked();
        check_lt!(0, map.number_of_buckets(), c"0 < map->NumberOfBuckets()");
        check_eq!(0, map.number_of_elements(), c"0 == map->NumberOfElements()");
        let mut map = empty;
        check!(map.find_entry::<{ OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE }, { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET }>(isolate, TaggedObject::from_tagged_impl(key1.deref_smi().base)).is_not_found(), c"map->FindEntry(isolate, *key1).is_not_found()");
        test_empty_ordered_hash_table_ordered_hash_map(isolate, factory, map);
        let mut map = empty;
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::from_direct_handle_smi(key1),
            DirectHandle::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        check_eq!(1, map.number_of_elements(), c"1 == map->NumberOfElements()");
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let mut map = empty;
        map = OrderedHashTable::<OrderedHashMap, 2>::clear::<
            { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
            { OrderedHashMap::PREFIX_SIZE },
        >(isolate, map);
        test_empty_ordered_hash_table_ordered_hash_map(isolate, factory, map);
        let mut map = empty;
        map = OrderedHashMap::rehash::<_, MaybeHandle<OrderedHashMap>>(isolate, map).to_handle_checked();
        test_empty_ordered_hash_table_ordered_hash_map(isolate, factory, map);
        let mut map = empty;
        map = OrderedHashTable::<OrderedHashMap, 2>::shrink(isolate, map);
        test_empty_ordered_hash_table_ordered_hash_map(isolate, factory, map);
        let mut map = empty;
        OrderedHashTable::<OrderedHashMap, 2>::delete::<
            { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
            { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
            { OrderedHashMap::PREFIX_SIZE },
        >(isolate, map.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base));
        test_empty_ordered_hash_table_ordered_hash_map(isolate, factory, map);
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_HASH_MAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_zero_size_ordered_hash_map_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_HASH_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"ZeroSizeOrderedHashMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2219)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 2219), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 2219), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestZeroSizeOrderedHashMapTest>(TestFactoryImpl::<OrderedHashTableTestZeroSizeOrderedHashMapTest>::new_ordered_hash_table_test_zero_size_ordered_hash_map_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestZeroSizeOrderedHashMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_HASH_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestZeroSizeOrderedHashMapTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedHashMapTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedHashMapTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedHashMapTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedHashMapTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedHashMapTest),
    pub setup: unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedHashMapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_HASH_MAP_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestZeroSizeOrderedHashMapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestZeroSizeOrderedHashMapTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestZeroSizeOrderedHashSetTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestZeroSizeOrderedHashSetTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestZeroSizeOrderedHashSetTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let ro_roots = ReadOnlyRoots::from_isolate(isolate);
        let key1 = DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), isolate);
        DirectHandle::<Smi, Handle<Smi>>::with_object_smi(Smi::from_int(1), isolate);
        let empty = Handle_2::with_object(Tagged::from_tagged_read_only(ro_roots.empty_ordered_hash_set()), isolate);
        let mut set = empty;
        check_eq!(0, set.number_of_buckets(), c"0 == set->NumberOfBuckets()");
        check_eq!(0, set.number_of_elements(), c"0 == set->NumberOfElements()");
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        test_empty_ordered_hash_table_ordered_hash_set(isolate, factory, set);
        let mut set = empty;
        set = OrderedHashTable::<OrderedHashSet, 1>::ensure_capacity_for_adding(isolate, set).to_handle_checked();
        check_lt!(0, set.number_of_buckets(), c"0 < set->NumberOfBuckets()");
        check_eq!(0, set.number_of_elements(), c"0 == set->NumberOfElements()");
        let mut set = empty;
        check!(set.find_entry::<{ OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE }, { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET }>(isolate, TaggedObject::from_tagged_impl(key1.deref_smi().base)).is_not_found(), c"set->FindEntry(isolate, *key1).is_not_found()");
        test_empty_ordered_hash_table_ordered_hash_set(isolate, factory, set);
        let mut set = empty;
        set = OrderedHashSet::add_handle(isolate, set, DirectHandle::from_direct_handle_smi(key1)).to_handle_checked();
        check_eq!(1, set.number_of_elements(), c"1 == set->NumberOfElements()");
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        let mut set = empty;
        set = OrderedHashTable::<OrderedHashSet, 1>::clear::<
            { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
            { OrderedHashSet::PREFIX_SIZE },
        >(isolate, set);
        test_empty_ordered_hash_table_ordered_hash_set(isolate, factory, set);
        let mut set = empty;
        set = OrderedHashSet::rehash::<_, MaybeHandle<OrderedHashSet>>(isolate, set).to_handle_checked();
        test_empty_ordered_hash_table_ordered_hash_set(isolate, factory, set);
        let mut set = empty;
        set = OrderedHashTable::<OrderedHashSet, 1>::shrink(isolate, set);
        test_empty_ordered_hash_table_ordered_hash_set(isolate, factory, set);
        let mut set = empty;
        OrderedHashTable::<OrderedHashSet, 1>::delete::<
            { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
            { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
            { OrderedHashSet::PREFIX_SIZE },
        >(isolate, set.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base));
        test_empty_ordered_hash_table_ordered_hash_set(isolate, factory, set);
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_HASH_SET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_zero_size_ordered_hash_set_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_HASH_SET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"ZeroSizeOrderedHashSet".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2293)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 2293), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 2293), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestZeroSizeOrderedHashSetTest>(TestFactoryImpl::<OrderedHashTableTestZeroSizeOrderedHashSetTest>::new_ordered_hash_table_test_zero_size_ordered_hash_set_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestZeroSizeOrderedHashSetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_HASH_SET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestZeroSizeOrderedHashSetTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedHashSetTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedHashSetTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedHashSetTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedHashSetTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedHashSetTest),
    pub setup: unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedHashSetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_HASH_SET_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestZeroSizeOrderedHashSetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestZeroSizeOrderedHashSetTestVtable {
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestZeroSizeOrderedNameDictionaryTest {
    pub base: TestWithNativeContext,
}

#[cfg(feature = "unittests")]
rt::derives!(OrderedHashTableTestZeroSizeOrderedNameDictionaryTest, base: TestWithNativeContext);

#[cfg(feature = "unittests")]
impl OrderedHashTableTestZeroSizeOrderedNameDictionaryTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let ro_roots = ReadOnlyRoots::from_isolate(isolate);
        let key1 =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"key1")));
        let value1 =
            <DirectHandle<String>>::from_handle(isolate.factory().internalize_utf8_string(string_view::of(c"value1")));
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        let empty =
            Handle_2::with_object(Tagged::from_tagged_read_only(ro_roots.empty_ordered_property_dictionary()), isolate);
        let mut dict = empty;
        check_eq!(0, dict.number_of_buckets(), c"0 == dict->NumberOfBuckets()");
        check_eq!(0, dict.number_of_elements(), c"0 == dict->NumberOfElements()");
        check!(
            !orderedhashtable_unittest::has_key(isolate, dict, TaggedObject::from_tagged_impl(key1.deref().base.base)),
            c"!HasKey(isolate, dict, *key1)"
        );
        test_empty_ordered_hash_table_ordered_name_dictionary(isolate, factory, dict);
        let mut dict = empty;
        check!(
            dict.find_entry(isolate, TaggedObject::from_tagged_impl(key1.deref().base.base)).is_not_found(),
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        test_empty_ordered_hash_table_ordered_name_dictionary(isolate, factory, dict);
        let mut dict = empty;
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::from_direct_handle(key1),
            DirectHandle::from_direct_handle(value1),
            details,
        )
        .to_handle_checked();
        check_eq!(1, dict.number_of_elements(), c"1 == dict->NumberOfElements()");
        check!(
            orderedhashtable_unittest::has_key(isolate, dict, TaggedObject::from_tagged_impl(key1.deref().base.base)),
            c"HasKey(isolate, dict, *key1)"
        );
        let mut dict = empty;
        dict = OrderedNameDictionary::rehash_handle(isolate, dict, 0).to_handle_checked();
        test_empty_ordered_hash_table_ordered_name_dictionary(isolate, factory, dict);
        let mut dict = empty;
        dict = OrderedHashTable::<OrderedNameDictionary, 3>::shrink(isolate, dict);
        test_empty_ordered_hash_table_ordered_name_dictionary(isolate, factory, dict);
    }
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_NAME_DICTIONARY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_ordered_hash_table_test_zero_size_ordered_name_dictionary_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_NAME_DICTIONARY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OrderedHashTableTest".p(), rt::zeroed!(allocator<i8>))).0), c"ZeroSizeOrderedNameDictionary".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2368)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 2368), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/orderedhashtable-unittest.cc".p(), 2368), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOrderedHashTableTestZeroSizeOrderedNameDictionaryTest>(TestFactoryImpl::<OrderedHashTableTestZeroSizeOrderedNameDictionaryTest>::new_ordered_hash_table_test_zero_size_ordered_name_dictionary_test())).0).release().cast())
    };
}

#[cfg(feature = "unittests")]
impl OrderedHashTableTestZeroSizeOrderedNameDictionaryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_NAME_DICTIONARY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestZeroSizeOrderedNameDictionaryTestVtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedNameDictionaryTest),
    pub delete: unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedNameDictionaryTest),
    pub set_up: unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedNameDictionaryTest),
    pub tear_down: unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedNameDictionaryTest),
    pub test_body: unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedNameDictionaryTest),
    pub setup:
        unsafe fn(*mut OrderedHashTableTestZeroSizeOrderedNameDictionaryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_NAME_DICTIONARY_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestZeroSizeOrderedNameDictionaryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OrderedHashTableTestZeroSizeOrderedNameDictionaryTestVtable {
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
