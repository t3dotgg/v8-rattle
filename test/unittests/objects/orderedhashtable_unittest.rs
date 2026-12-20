// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/orderedhashtable-unittest.cc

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
    UniquePtrOrderedHashTableTestZeroSizeOrderedNameDictionaryTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorObjectHandleAllocator;
use crate::src::base::logging;
use crate::src::base::logging::{check, check_eq, check_lt, cmp_eq_impl_i32, cmp_lt_impl, v8_fatal};
use crate::src::common::globals::{
    AllocationType, SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, SMALL_ORDERED_HASH_SET_MIN_CAPACITY,
};
use crate::src::copies::base::logging::{cmp_eq_impl_internal_index, cmp_eq_impl_object};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::heap_object::{HeapObject, is_ordered_name_dictionary, is_small_ordered_name_dictionary};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::ordered_hash_table::{
    Delete, HasKey, OrderedHashMap, OrderedHashMapHandler, OrderedHashSet, OrderedHashSetHandler, OrderedHashTable,
    OrderedHashTableHandler, OrderedNameDictionary, OrderedNameDictionaryHandler, SmallOrderedHashMap,
    SmallOrderedHashSet, SmallOrderedHashTable, SmallOrderedHashTableImpl, SmallOrderedNameDictionary,
};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{PropertyCellType, PropertyDetails, PropertyKind, READ_ONLY};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_smi_smi;
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_smi;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixinTestWithContext, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn copy_hash_code(from: DirectHandle<JSReceiver>, to: DirectHandle<JSReceiver>) {
    let hash = Smi::to_int(Object::get_hash(TaggedObject::from_tagged_impl(from.deref().base.base)));
    JSReceiver::set_identity_hash(to.arrow().arrow().arrow(), hash);
}

pub unsafe fn verify(isolate: *mut Isolate, obj: DirectHandle<HeapObject>) {}

pub unsafe fn add(
    isolate: *mut Isolate,
    table: Handle<OrderedHashMap>,
    key: Handle<String>,
    value: Handle<String>,
    details: PropertyDetails,
) -> Handle<OrderedHashMap> {
    OrderedHashMap::add(
        isolate,
        table,
        DirectHandle::<Object>::from_handle_string(key),
        DirectHandle::<Object>::from_handle_string(value),
    )
    .to_handle_checked()
}

pub unsafe fn add_ordered_hash_set(
    isolate: *mut Isolate,
    table: Handle<OrderedHashSet>,
    key: Handle<String>,
    value: Handle<String>,
    details: PropertyDetails,
) -> Handle<OrderedHashSet> {
    OrderedHashSet::add_handle(isolate, table, DirectHandle::<Object>::from_handle_string(key)).to_handle_checked()
}

pub unsafe fn add_ordered_name_dictionary(
    isolate: *mut Isolate,
    table: Handle<OrderedNameDictionary>,
    key: Handle<String>,
    value: Handle<String>,
    details: PropertyDetails,
) -> Handle<OrderedNameDictionary> {
    OrderedNameDictionary::add(
        isolate,
        table,
        DirectHandle::<Name>::from_handle_string(key),
        DirectHandle::<Object>::from_handle_string(value),
        details,
    )
    .to_handle_checked()
}

/// version for
/// OrderedHashMap, OrderedHashSet
pub unsafe fn has_key<T: Copy, const N: i32>(isolate: *mut Isolate, table: Handle<T>, key: TaggedObject) -> bool
where
    OrderedHashTable<T, N>: HasKey<T>,
{
    <OrderedHashTable<T, N> as HasKey<T>>::has_key(isolate, table.deref(), key)
}

pub unsafe fn has_key_ordered_name_dictionary(
    isolate: *mut Isolate,
    table: Handle<OrderedNameDictionary>,
    key: TaggedObject,
) -> bool {
    OrderedNameDictionary::find_entry::<Isolate>(table.arrow().arrow(), isolate, key).is_found()
}

/// version for
/// OrderedHashTable, OrderedHashSet
pub unsafe fn delete<T: Copy, const N: i32>(isolate: *mut Isolate, table: Handle<T>, key: TaggedObject) -> Handle<T>
where
    OrderedHashTable<T, N>: Delete<T>,
{
    <OrderedHashTable<T, N> as Delete<T>>::delete(isolate, table.deref(), key);
    table
}

pub unsafe fn delete_ordered_name_dictionary(
    isolate: *mut Isolate,
    table: Handle<OrderedNameDictionary>,
    key: TaggedObject,
) -> Handle<OrderedNameDictionary> {
    // OrderedNameDictionary doesn't have Delete, but only delete_entry, which
    // requires the key to be deleted to be present
    let entry = OrderedNameDictionary::find_entry::<Isolate>(table.arrow().arrow(), isolate, key);
    if entry.is_not_found() {
        return table;
    }
    OrderedNameDictionary::delete_entry(isolate, table, entry)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashSetInsertionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedHashSetInsertionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            Factory::new_small_ordered_hash_set(factory, SMALL_ORDERED_HASH_SET_MIN_CAPACITY, AllocationType::Young);
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfElements()"
        );
        // Add a new key.
        let key1 = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"!set->HasKey(isolate, key1)"
        );
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::<Object>::from_direct_handle_smi(key1))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"1 == set->NumberOfElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"set->HasKey(isolate, key1)"
        );
        // Add existing key.
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::<Object>::from_direct_handle_smi(key1))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"1 == set->NumberOfElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"set->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            AllocationType::Young,
        ));
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"!set->HasKey(isolate, key2)"
        );
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::<Object>::from_direct_handle(key2))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"set->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"set->HasKey(isolate, key2)"
        );
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::<Object>::from_direct_handle(key2))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"set->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"set->HasKey(isolate, key2)"
        );
        let key3 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::Old));
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"!set->HasKey(isolate, key3)"
        );
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::<Object>::from_direct_handle_symbol(key3))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            3,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"3 == set->NumberOfElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"set->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"set->HasKey(isolate, key2)"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"set->HasKey(isolate, key3)"
        );
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::<Object>::from_direct_handle_symbol(key3))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            3,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"3 == set->NumberOfElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"set->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"set->HasKey(isolate, key2)"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"set->HasKey(isolate, key3)"
        );
        let key4 = DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
            factory as *mut FactoryBase<Factory>,
            42.0,
        ));
        check!(!SmallOrderedHashSet::has_key(set.arrow().arrow(), isolate, key4), c"!set->HasKey(isolate, key4)");
        set = SmallOrderedHashSet::add(isolate, set, key4).to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"4 == set->NumberOfElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"set->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"set->HasKey(isolate, key2)"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"set->HasKey(isolate, key3)"
        );
        check!(SmallOrderedHashSet::has_key(set.arrow().arrow(), isolate, key4), c"set->HasKey(isolate, key4)");
        set = SmallOrderedHashSet::add(isolate, set, key4).to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"4 == set->NumberOfElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"set->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"set->HasKey(isolate, key2)"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"set->HasKey(isolate, key3)"
        );
        check!(SmallOrderedHashSet::has_key(set.arrow().arrow(), isolate, key4), c"set->HasKey(isolate, key4)");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedHashSetInsertionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedHashSetInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                97,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedHashSetInsertionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestSmallOrderedHashSetInsertionTest>>(TestFactoryImplVtable::<OrderedHashTableTestSmallOrderedHashSetInsertionTest>::new_ordered_hash_table_test_small_ordered_hash_set_insertion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedHashSetInsertionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_INSERTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_INSERTION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashSetInsertionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashSetInsertionTestVtable {
        destroy: OrderedHashTableTestSmallOrderedHashSetInsertionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedHashSetInsertionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedHashSetInsertionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashMapInsertionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedHashMapInsertionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            Factory::new_small_ordered_hash_map(factory, SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfElements()"
        );
        // Add a new key.
        let key1 = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        let value1 = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"!map->HasKey(isolate, key1)"
        );
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle_smi(key1),
            DirectHandle::<Object>::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"1 == map->NumberOfElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"map->HasKey(isolate, key1)"
        );
        // Add existing key.
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle_smi(key1),
            DirectHandle::<Object>::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"1 == map->NumberOfElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"map->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            AllocationType::Young,
        ));
        let value = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            AllocationType::Young,
        ));
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"!map->HasKey(isolate, key2)"
        );
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle(key2),
            DirectHandle::<Object>::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"map->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"map->HasKey(isolate, key2)"
        );
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle(key2),
            DirectHandle::<Object>::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"map->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"map->HasKey(isolate, key2)"
        );
        let key3 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::Old));
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"!map->HasKey(isolate, key3)"
        );
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle_symbol(key3),
            DirectHandle::<Object>::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            3,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"3 == map->NumberOfElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"map->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"map->HasKey(isolate, key2)"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"map->HasKey(isolate, key3)"
        );
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle_symbol(key3),
            DirectHandle::<Object>::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            3,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"3 == map->NumberOfElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"map->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"map->HasKey(isolate, key2)"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"map->HasKey(isolate, key3)"
        );
        let key4 = DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
            factory as *mut FactoryBase<Factory>,
            42.0,
        ));
        check!(!SmallOrderedHashMap::has_key(map.arrow().arrow(), isolate, key4), c"!map->HasKey(isolate, key4)");
        map = SmallOrderedHashMap::add(isolate, map, key4, DirectHandle::<Object>::from_direct_handle(value))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"4 == map->NumberOfElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"map->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"map->HasKey(isolate, key2)"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"map->HasKey(isolate, key3)"
        );
        check!(SmallOrderedHashMap::has_key(map.arrow().arrow(), isolate, key4), c"map->HasKey(isolate, key4)");
        map = SmallOrderedHashMap::add(isolate, map, key4, DirectHandle::<Object>::from_direct_handle(value))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"4 == map->NumberOfElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"map->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"map->HasKey(isolate, key2)"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"map->HasKey(isolate, key3)"
        );
        check!(SmallOrderedHashMap::has_key(map.arrow().arrow(), isolate, key4), c"map->HasKey(isolate, key4)");
    }
}

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_INSERTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_map_insertion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_INSERTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedHashMapInsertionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedHashMapInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                178,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedHashMapInsertionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestSmallOrderedHashMapInsertionTest>>(TestFactoryImplVtable::<OrderedHashTableTestSmallOrderedHashMapInsertionTest>::new_ordered_hash_table_test_small_ordered_hash_map_insertion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedHashMapInsertionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_INSERTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_INSERTION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashMapInsertionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashMapInsertionTestVtable {
        destroy: OrderedHashTableTestSmallOrderedHashMapInsertionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedHashMapInsertionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedHashMapInsertionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            Factory::new_small_ordered_hash_set(factory, SMALL_ORDERED_HASH_SET_MIN_CAPACITY, AllocationType::Young);
        let key1 = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::<Object>::from_direct_handle_js_object(key1))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"1 == set->NumberOfElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_object(key1)
            ),
            c"set->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        copy_hash_code(
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(key1),
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(key2),
        );
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::<Object>::from_direct_handle_js_object(key2))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_object(key1)
            ),
            c"set->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_object(key2)
            ),
            c"set->HasKey(isolate, key2)"
        );
    }
}

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_set_duplicate_hash_code_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedHashSetDuplicateHashCode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                261,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest>>(TestFactoryImplVtable::<OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest>::new_ordered_hash_table_test_small_ordered_hash_set_duplicate_hash_code_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTestVtable {
        destroy: OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            Factory::new_small_ordered_hash_map(factory, SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        let value = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        let key1 = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle_js_object(key1),
            DirectHandle::<Object>::from_direct_handle_js_object(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"1 == map->NumberOfElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_object(key1)
            ),
            c"map->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        copy_hash_code(
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(key1),
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(key2),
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
        let _cmp = cmp_eq_impl_object(hash1, hash2);
        rt::check!(_cmp, v8_fatal, c"hash1 == hash2");
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle_js_object(key2),
            DirectHandle::<Object>::from_direct_handle_js_object(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_object(key1)
            ),
            c"map->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_object(key2)
            ),
            c"map->HasKey(isolate, key2)"
        );
    }
}

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_map_duplicate_hash_code_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedHashMapDuplicateHashCode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    285,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                285,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                285,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest>>(TestFactoryImplVtable::<OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest>::new_ordered_hash_table_test_small_ordered_hash_map_duplicate_hash_code_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTestVtable {
        destroy: OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashSetGrowTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedHashSetGrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            Factory::new_small_ordered_hash_set(factory, SMALL_ORDERED_HASH_SET_MIN_CAPACITY, AllocationType::Young);
        rt::scoped!(VectorObjectHandleAllocator, keys = VectorObjectHandleAllocator::new());
        for i in 0..254i32 {
            let key = Handle::<Smi>::with_object_smi(Smi::from_int(i), isolate);
            VectorObjectHandleAllocator::push_back_move_move(&raw mut keys, Handle::<Object>::from_handle::<Smi>(key));
        }
        for i in 0..4usize {
            set = SmallOrderedHashSet::add(
                isolate,
                set,
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        }
        for i in 0..4usize {
            check!(
                SmallOrderedHashSet::has_key(
                    set.arrow().arrow(),
                    isolate,
                    DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i))
                ),
                c"set->HasKey(isolate, keys[i])"
            );
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        }
        check_eq!(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"4 == set->NumberOfElements()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        for i in 4..8usize {
            set = SmallOrderedHashSet::add(
                isolate,
                set,
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        }
        for i in 0..8usize {
            check!(
                SmallOrderedHashSet::has_key(
                    set.arrow().arrow(),
                    isolate,
                    DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i))
                ),
                c"set->HasKey(isolate, keys[i])"
            );
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        }
        check_eq!(
            8,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"8 == set->NumberOfElements()"
        );
        check_eq!(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"4 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        for i in 8..16usize {
            set = SmallOrderedHashSet::add(
                isolate,
                set,
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        }
        for i in 0..16usize {
            check!(
                SmallOrderedHashSet::has_key(
                    set.arrow().arrow(),
                    isolate,
                    DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i))
                ),
                c"set->HasKey(isolate, keys[i])"
            );
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        }
        check_eq!(
            16,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"16 == set->NumberOfElements()"
        );
        check_eq!(
            8,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"8 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        for i in 16..32usize {
            set = SmallOrderedHashSet::add(
                isolate,
                set,
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        }
        for i in 0..32usize {
            check!(
                SmallOrderedHashSet::has_key(
                    set.arrow().arrow(),
                    isolate,
                    DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i))
                ),
                c"set->HasKey(isolate, keys[i])"
            );
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        }
        check_eq!(
            32,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"32 == set->NumberOfElements()"
        );
        check_eq!(
            16,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"16 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        for i in 32..64usize {
            set = SmallOrderedHashSet::add(
                isolate,
                set,
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        }
        for i in 0..64usize {
            check!(
                SmallOrderedHashSet::has_key(
                    set.arrow().arrow(),
                    isolate,
                    DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i))
                ),
                c"set->HasKey(isolate, keys[i])"
            );
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        }
        check_eq!(
            64,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"64 == set->NumberOfElements()"
        );
        check_eq!(
            32,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"32 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        for i in 64..128usize {
            set = SmallOrderedHashSet::add(
                isolate,
                set,
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        }
        for i in 0..128usize {
            check!(
                SmallOrderedHashSet::has_key(
                    set.arrow().arrow(),
                    isolate,
                    DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i))
                ),
                c"set->HasKey(isolate, keys[i])"
            );
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        }
        check_eq!(
            128,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"128 == set->NumberOfElements()"
        );
        check_eq!(
            64,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"64 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        for i in 128..254usize {
            set = SmallOrderedHashSet::add(
                isolate,
                set,
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        }
        for i in 0..254usize {
            check!(
                SmallOrderedHashSet::has_key(
                    set.arrow().arrow(),
                    isolate,
                    DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i))
                ),
                c"set->HasKey(isolate, keys[i])"
            );
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        }
        check_eq!(
            254,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"254 == set->NumberOfElements()"
        );
        check_eq!(
            127,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"127 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
    }
}

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_GROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_set_grow_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_GROW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedHashSetGrowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedHashSetGrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    315,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                315,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                315,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedHashSetGrowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestSmallOrderedHashSetGrowTest>>(TestFactoryImplVtable::<OrderedHashTableTestSmallOrderedHashSetGrowTest>::new_ordered_hash_table_test_small_ordered_hash_set_grow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedHashSetGrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_GROW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_GROW_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashSetGrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashSetGrowTestVtable {
        destroy: OrderedHashTableTestSmallOrderedHashSetGrowTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedHashSetGrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedHashSetGrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashMapGrowTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedHashMapGrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            Factory::new_small_ordered_hash_map(factory, SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        rt::scoped!(VectorObjectHandleAllocator, keys = VectorObjectHandleAllocator::new());
        for i in 0..254i32 {
            let key = Handle::<Smi>::with_object_smi(Smi::from_int(i), isolate);
            VectorObjectHandleAllocator::push_back_move_move(&raw mut keys, Handle::<Object>::from_handle::<Smi>(key));
        }
        for i in 0..4usize {
            map = SmallOrderedHashMap::add(
                isolate,
                map,
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        }
        for i in 0..4usize {
            check!(
                SmallOrderedHashMap::has_key(
                    map.arrow().arrow(),
                    isolate,
                    DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i))
                ),
                c"map->HasKey(isolate, keys[i])"
            );
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        }
        check_eq!(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"4 == map->NumberOfElements()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        for i in 4..8usize {
            map = SmallOrderedHashMap::add(
                isolate,
                map,
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        }
        for i in 0..8usize {
            check!(
                SmallOrderedHashMap::has_key(
                    map.arrow().arrow(),
                    isolate,
                    DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i))
                ),
                c"map->HasKey(isolate, keys[i])"
            );
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        }
        check_eq!(
            8,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"8 == map->NumberOfElements()"
        );
        check_eq!(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"4 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        for i in 8..16usize {
            map = SmallOrderedHashMap::add(
                isolate,
                map,
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        }
        for i in 0..16usize {
            check!(
                SmallOrderedHashMap::has_key(
                    map.arrow().arrow(),
                    isolate,
                    DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i))
                ),
                c"map->HasKey(isolate, keys[i])"
            );
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        }
        check_eq!(
            16,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"16 == map->NumberOfElements()"
        );
        check_eq!(
            8,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"8 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        for i in 16..32usize {
            map = SmallOrderedHashMap::add(
                isolate,
                map,
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        }
        for i in 0..32usize {
            check!(
                SmallOrderedHashMap::has_key(
                    map.arrow().arrow(),
                    isolate,
                    DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i))
                ),
                c"map->HasKey(isolate, keys[i])"
            );
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        }
        check_eq!(
            32,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"32 == map->NumberOfElements()"
        );
        check_eq!(
            16,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"16 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        for i in 32..64usize {
            map = SmallOrderedHashMap::add(
                isolate,
                map,
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        }
        for i in 0..64usize {
            check!(
                SmallOrderedHashMap::has_key(
                    map.arrow().arrow(),
                    isolate,
                    DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i))
                ),
                c"map->HasKey(isolate, keys[i])"
            );
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        }
        check_eq!(
            64,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"64 == map->NumberOfElements()"
        );
        check_eq!(
            32,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"32 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        for i in 64..128usize {
            map = SmallOrderedHashMap::add(
                isolate,
                map,
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        }
        for i in 0..128usize {
            check!(
                SmallOrderedHashMap::has_key(
                    map.arrow().arrow(),
                    isolate,
                    DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i))
                ),
                c"map->HasKey(isolate, keys[i])"
            );
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        }
        check_eq!(
            128,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"128 == map->NumberOfElements()"
        );
        check_eq!(
            64,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"64 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        for i in 128..254usize {
            map = SmallOrderedHashMap::add(
                isolate,
                map,
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
                DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i)),
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        }
        for i in 0..254usize {
            check!(
                SmallOrderedHashMap::has_key(
                    map.arrow().arrow(),
                    isolate,
                    DirectHandle::<Object>::from_handle(*VectorObjectHandleAllocator::index(&raw mut keys, i))
                ),
                c"map->HasKey(isolate, keys[i])"
            );
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        }
        check_eq!(
            254,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"254 == map->NumberOfElements()"
        );
        check_eq!(
            127,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"127 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
    }
}

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_GROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_map_grow_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_GROW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedHashMapGrowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedHashMapGrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    433,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                433,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                433,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedHashMapGrowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestSmallOrderedHashMapGrowTest>>(TestFactoryImplVtable::<OrderedHashTableTestSmallOrderedHashMapGrowTest>::new_ordered_hash_table_test_small_ordered_hash_map_grow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedHashMapGrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_GROW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_GROW_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashMapGrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashMapGrowTestVtable {
        destroy: OrderedHashTableTestSmallOrderedHashMapGrowTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedHashMapGrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedHashMapGrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashTableInsertionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedHashTableInsertionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map = Factory::new_ordered_hash_map(factory);
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"0 == map->NumberOfElements()"
        );
        // Add a new key.
        let key1 = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        let value1 = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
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
            DirectHandle::<Object>::from_direct_handle_smi(key1),
            DirectHandle::<Object>::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"1 == map->NumberOfElements()"
        );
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
            DirectHandle::<Object>::from_direct_handle_smi(key1),
            DirectHandle::<Object>::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"1 == map->NumberOfElements()"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let key2 = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            AllocationType::Young,
        ));
        let value = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"bar".as_ptr(),
            AllocationType::Young,
        ));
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
            DirectHandle::<Object>::from_direct_handle(key2),
            DirectHandle::<Object>::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfElements()"
        );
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
            DirectHandle::<Object>::from_direct_handle(key2),
            DirectHandle::<Object>::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfElements()"
        );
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
        let key3 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::Old));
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
            DirectHandle::<Object>::from_direct_handle_symbol(key3),
            DirectHandle::<Object>::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            3,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"3 == map->NumberOfElements()"
        );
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
            DirectHandle::<Object>::from_direct_handle_symbol(key3),
            DirectHandle::<Object>::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            3,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"3 == map->NumberOfElements()"
        );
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
        let key4 = DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
            factory as *mut FactoryBase<Factory>,
            42.0,
        ));
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::has_key(isolate, map.deref(), key4.deref_object()),
            c"!OrderedHashMap::HasKey(isolate, *map, *key4)"
        );
        map = OrderedHashMap::add(isolate, map, key4, DirectHandle::<Object>::from_direct_handle(value))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            4,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"4 == map->NumberOfElements()"
        );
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
        map = OrderedHashMap::add(isolate, map, key4, DirectHandle::<Object>::from_direct_handle(value))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            4,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"4 == map->NumberOfElements()"
        );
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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_TABLE_INSERTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_hash_table_insertion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_TABLE_INSERTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedHashTableInsertionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedHashTableInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    558,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                558,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                558,
            ),
            UniquePtrOrderedHashTableTestOrderedHashTableInsertionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedHashTableInsertionTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedHashTableInsertionTest>::new_ordered_hash_table_test_ordered_hash_table_insertion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedHashTableInsertionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_HASH_TABLE_INSERTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_TABLE_INSERTION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashTableInsertionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedHashTableInsertionTestVtable {
        destroy: OrderedHashTableTestOrderedHashTableInsertionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedHashTableInsertionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedHashTableInsertionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map = Factory::new_ordered_hash_map(factory);
        let key1 = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        let value = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle_js_object(key1),
            DirectHandle::<Object>::from_direct_handle_js_object(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"1 == map->NumberOfElements()"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let key2 = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        copy_hash_code(
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(key1),
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(key2),
        );
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle_js_object(key2),
            DirectHandle::<Object>::from_direct_handle_js_object(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfElements()"
        );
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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_hash_map_duplicate_hash_code_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedHashMapDuplicateHashCodeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedHashMapDuplicateHashCode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    641,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                641,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                641,
            ),
            UniquePtrOrderedHashTableTestOrderedHashMapDuplicateHashCodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest>::new_ordered_hash_table_test_ordered_hash_map_duplicate_hash_code_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashMapDuplicateHashCodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedHashMapDuplicateHashCodeTestVtable {
        destroy: OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedHashMapDuplicateHashCodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashMapDeletionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedHashMapDeletionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let value1 = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        let value = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"bar".as_ptr(),
            AllocationType::Young,
        ));
        let mut map = Factory::new_ordered_hash_map(factory);
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"0 == map->NumberOfElements()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
        // Delete from an empty hash table
        let key1 = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::delete(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashMap::Delete(isolate, *map, *key1)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"0 == map->NumberOfElements()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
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
            DirectHandle::<Object>::from_direct_handle_smi(key1),
            DirectHandle::<Object>::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"1 == map->NumberOfElements()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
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
            OrderedHashTable::<OrderedHashMap, 2>::delete(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::Delete(isolate, *map, *key1)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"0 == map->NumberOfElements()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"1 == map->NumberOfDeletedElements()"
        );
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
            DirectHandle::<Object>::from_direct_handle_smi(key1),
            DirectHandle::<Object>::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"1 == map->NumberOfElements()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"1 == map->NumberOfDeletedElements()"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let key2 = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            AllocationType::Young,
        ));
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
            DirectHandle::<Object>::from_direct_handle(key2),
            DirectHandle::<Object>::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfElements()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"1 == map->NumberOfDeletedElements()"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        let key3 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::Old));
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
            DirectHandle::<Object>::from_direct_handle_symbol(key3),
            DirectHandle::<Object>::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            3,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"3 == map->NumberOfElements()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"1 == map->NumberOfDeletedElements()"
        );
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
            OrderedHashTable::<OrderedHashMap, 2>::delete(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashMap::Delete(isolate, *map, *key1)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfElements()"
        );
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfDeletedElements()"
        );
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
            OrderedHashTable::<OrderedHashMap, 2>::delete(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"OrderedHashMap::Delete(isolate, *map, *key2)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"1 == map->NumberOfElements()"
        );
        check_eq!(
            3,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"3 == map->NumberOfDeletedElements()"
        );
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
            OrderedHashTable::<OrderedHashMap, 2>::delete(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"OrderedHashMap::Delete(isolate, *map, *key3)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"0 == map->NumberOfElements()"
        );
        check_eq!(
            4,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"4 == map->NumberOfDeletedElements()"
        );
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
            !OrderedHashTable::<OrderedHashMap, 2>::delete(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"!OrderedHashMap::Delete(isolate, *map, *key3)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"0 == map->NumberOfElements()"
        );
        check_eq!(
            4,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"4 == map->NumberOfDeletedElements()"
        );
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
            DirectHandle::<Object>::from_direct_handle_smi(key1),
            DirectHandle::<Object>::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"1 == map->NumberOfElements()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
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
            !OrderedHashTable::<OrderedHashMap, 2>::delete(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashMap::Delete(isolate, *map, *key2)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"1 == map->NumberOfElements()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DELETION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_hash_map_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DELETION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedHashMapDeletionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedHashMapDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    666,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                666,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                666,
            ),
            UniquePtrOrderedHashTableTestOrderedHashMapDeletionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedHashMapDeletionTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedHashMapDeletionTest>::new_ordered_hash_table_test_ordered_hash_map_deletion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedHashMapDeletionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DELETION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashMapDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedHashMapDeletionTestVtable {
        destroy: OrderedHashTableTestOrderedHashMapDeletionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedHashMapDeletionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedHashMapDeletionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashMapDeletionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedHashMapDeletionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let value1 = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        let value = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"bar".as_ptr(),
            AllocationType::Young,
        ));
        let mut map =
            Factory::new_small_ordered_hash_map(factory, SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfElements()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
        // Delete from an empty hash table
        let key1 = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !SmallOrderedHashMap::delete(isolate, map.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"!SmallOrderedHashMap::Delete(isolate, *map, *key1)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfElements()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"!map->HasKey(isolate, key1)"
        );
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle_smi(key1),
            DirectHandle::<Object>::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"1 == map->NumberOfElements()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"map->HasKey(isolate, key1)"
        );
        // Delete single existing key
        check!(
            SmallOrderedHashMap::delete(isolate, map.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"SmallOrderedHashMap::Delete(isolate, *map, *key1)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfElements()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"1 == map->NumberOfDeletedElements()"
        );
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"!map->HasKey(isolate, key1)"
        );
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle_smi(key1),
            DirectHandle::<Object>::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"1 == map->NumberOfElements()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"1 == map->NumberOfDeletedElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"map->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            AllocationType::Young,
        ));
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"!map->HasKey(isolate, key2)"
        );
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle(key2),
            DirectHandle::<Object>::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfElements()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"1 == map->NumberOfDeletedElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"map->HasKey(isolate, key2)"
        );
        let key3 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::Old));
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"!map->HasKey(isolate, key3)"
        );
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle_symbol(key3),
            DirectHandle::<Object>::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            3,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"3 == map->NumberOfElements()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"1 == map->NumberOfDeletedElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"map->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"map->HasKey(isolate, key2)"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"map->HasKey(isolate, key3)"
        );
        // Delete multiple existing keys
        check!(
            SmallOrderedHashMap::delete(isolate, map.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"SmallOrderedHashMap::Delete(isolate, *map, *key1)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfElements()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfDeletedElements()"
        );
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"!map->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"map->HasKey(isolate, key2)"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"map->HasKey(isolate, key3)"
        );
        check!(
            SmallOrderedHashMap::delete(isolate, map.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"SmallOrderedHashMap::Delete(isolate, *map, *key2)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"1 == map->NumberOfElements()"
        );
        check_eq!(
            3,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"3 == map->NumberOfDeletedElements()"
        );
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"!map->HasKey(isolate, key1)"
        );
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"!map->HasKey(isolate, key2)"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"map->HasKey(isolate, key3)"
        );
        check!(
            SmallOrderedHashMap::delete(isolate, map.deref(), TaggedObject::from_tagged_impl(key3.deref().base.base)),
            c"SmallOrderedHashMap::Delete(isolate, *map, *key3)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfElements()"
        );
        check_eq!(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"4 == map->NumberOfDeletedElements()"
        );
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"!map->HasKey(isolate, key1)"
        );
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"!map->HasKey(isolate, key2)"
        );
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"!map->HasKey(isolate, key3)"
        );
        // Delete non existent key from non new hash table
        check!(
            !SmallOrderedHashMap::delete(isolate, map.deref(), TaggedObject::from_tagged_impl(key3.deref().base.base)),
            c"!SmallOrderedHashMap::Delete(isolate, *map, *key3)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfElements()"
        );
        check_eq!(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"4 == map->NumberOfDeletedElements()"
        );
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"!map->HasKey(isolate, key1)"
        );
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"!map->HasKey(isolate, key2)"
        );
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"!map->HasKey(isolate, key3)"
        );
        // Delete non existent key from non empty hash table
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle_smi(key1),
            DirectHandle::<Object>::from_direct_handle(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"1 == map->NumberOfElements()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"map->HasKey(isolate, key1)"
        );
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"!map->HasKey(isolate, key2)"
        );
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"!map->HasKey(isolate, key3)"
        );
        check!(
            !SmallOrderedHashMap::delete(isolate, map.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"!SmallOrderedHashMap::Delete(isolate, *map, *key2)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"1 == map->NumberOfElements()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"map->HasKey(isolate, key1)"
        );
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"!map->HasKey(isolate, key2)"
        );
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"!map->HasKey(isolate, key3)"
        );
    }
}

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DELETION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_map_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DELETION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedHashMapDeletionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedHashMapDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    788,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                788,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                788,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedHashMapDeletionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestSmallOrderedHashMapDeletionTest>>(TestFactoryImplVtable::<OrderedHashTableTestSmallOrderedHashMapDeletionTest>::new_ordered_hash_table_test_small_ordered_hash_map_deletion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedHashMapDeletionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DELETION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashMapDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashMapDeletionTestVtable {
        destroy: OrderedHashTableTestSmallOrderedHashMapDeletionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedHashMapDeletionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedHashMapDeletionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map = Factory::new_ordered_hash_map(factory);
        let key1 = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        let value = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle_js_object(key1),
            DirectHandle::<Object>::from_direct_handle_js_object(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"1 == map->NumberOfElements()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::has_key(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key1.deref().base.base)
            ),
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let key2 = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        copy_hash_code(
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(key1),
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(key2),
        );
        // We shouldn't be able to delete the key!
        check!(
            !OrderedHashTable::<OrderedHashMap, 2>::delete(
                isolate,
                map.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashMap::Delete(isolate, *map, *key2)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(map));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"1 == map->NumberOfElements()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_DELETION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_hash_map_duplicate_hash_code_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_DELETION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedHashMapDuplicateHashCodeDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    909,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                909,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                909,
            ),
            UniquePtrOrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest>::new_ordered_hash_table_test_ordered_hash_map_duplicate_hash_code_deletion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_DELETION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTestVtable {
        destroy: OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedHashMapDuplicateHashCodeDeletionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            Factory::new_small_ordered_hash_map(factory, SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, AllocationType::Young);
        let key1 = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        let value = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        map = SmallOrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle_js_object(key1),
            DirectHandle::<Object>::from_direct_handle_js_object(value),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"1 == map->NumberOfElements()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_object(key1)
            ),
            c"map->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        copy_hash_code(
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(key1),
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(key2),
        );
        // We shouldn't be able to delete the key!
        check!(
            !SmallOrderedHashMap::delete(isolate, map.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"!SmallOrderedHashMap::Delete(isolate, *map, *key2)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_map(map));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"2 == map->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"1 == map->NumberOfElements()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(
                map.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>
            ),
            c"0 == map->NumberOfDeletedElements()"
        );
        check!(
            SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_object(key1)
            ),
            c"map->HasKey(isolate, key1)"
        );
        check!(
            !SmallOrderedHashMap::has_key(
                map.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_object(key2)
            ),
            c"!map->HasKey(isolate, key2)"
        );
    }
}

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_DELETION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_map_duplicate_hash_code_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_DELETION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedHashMapDuplicateHashCodeDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    937,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                937,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                937,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest>>(TestFactoryImplVtable::<OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest>::new_ordered_hash_table_test_small_ordered_hash_map_duplicate_hash_code_deletion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_DELETION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_MAP_DUPLICATE_HASH_CODE_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTestVtable {
        destroy: OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedHashMapDuplicateHashCodeDeletionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashSetDeletionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedHashSetDeletionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set = Factory::new_ordered_hash_set(factory);
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(set));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"0 == set->NumberOfElements()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
        // Delete from an empty hash table
        let key1 = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::delete(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashSet::Delete(isolate, *set, *key1)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(set));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"0 == set->NumberOfElements()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        set = OrderedHashSet::add_handle(isolate, set, DirectHandle::<Object>::from_direct_handle_smi(key1))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(set));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"1 == set->NumberOfElements()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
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
            OrderedHashTable::<OrderedHashSet, 1>::delete(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashSet::Delete(isolate, *set, *key1)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(set));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"0 == set->NumberOfElements()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"1 == set->NumberOfDeletedElements()"
        );
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        set = OrderedHashSet::add_handle(isolate, set, DirectHandle::<Object>::from_direct_handle_smi(key1))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(set));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"1 == set->NumberOfElements()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"1 == set->NumberOfDeletedElements()"
        );
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        let key2 = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            AllocationType::Young,
        ));
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        set = OrderedHashSet::add_handle(isolate, set, DirectHandle::<Object>::from_direct_handle(key2))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(set));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfElements()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"1 == set->NumberOfDeletedElements()"
        );
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        let key3 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::Old));
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"!OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        set = OrderedHashSet::add_handle(isolate, set, DirectHandle::<Object>::from_direct_handle_symbol(key3))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(set));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            3,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"3 == set->NumberOfElements()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"1 == set->NumberOfDeletedElements()"
        );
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
            OrderedHashTable::<OrderedHashSet, 1>::delete(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            ),
            c"OrderedHashSet::Delete(isolate, *set, *key1)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(set));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfElements()"
        );
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfDeletedElements()"
        );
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
            OrderedHashTable::<OrderedHashSet, 1>::delete(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"OrderedHashSet::Delete(isolate, *set, *key2)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(set));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"1 == set->NumberOfElements()"
        );
        check_eq!(
            3,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"3 == set->NumberOfDeletedElements()"
        );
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
            OrderedHashTable::<OrderedHashSet, 1>::delete(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"OrderedHashSet::Delete(isolate, *set, *key3)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(set));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"0 == set->NumberOfElements()"
        );
        check_eq!(
            4,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"4 == set->NumberOfDeletedElements()"
        );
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
            !OrderedHashTable::<OrderedHashSet, 1>::delete(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key3.deref().base.base)
            ),
            c"!OrderedHashSet::Delete(isolate, *set, *key3)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(set));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"0 == set->NumberOfElements()"
        );
        check_eq!(
            4,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"4 == set->NumberOfDeletedElements()"
        );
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
        set = OrderedHashSet::add_handle(isolate, set, DirectHandle::<Object>::from_direct_handle_smi(key1))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(set));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"1 == set->NumberOfElements()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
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
            !OrderedHashTable::<OrderedHashSet, 1>::delete(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashSet::Delete(isolate, *set, *key2)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(set));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"1 == set->NumberOfElements()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_DELETION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_hash_set_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_DELETION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedHashSetDeletionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedHashSetDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    965,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                965,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                965,
            ),
            UniquePtrOrderedHashTableTestOrderedHashSetDeletionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedHashSetDeletionTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedHashSetDeletionTest>::new_ordered_hash_table_test_ordered_hash_set_deletion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedHashSetDeletionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_DELETION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashSetDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedHashSetDeletionTestVtable {
        destroy: OrderedHashTableTestOrderedHashSetDeletionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedHashSetDeletionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedHashSetDeletionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashSetDeletionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedHashSetDeletionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            Factory::new_small_ordered_hash_set(factory, SMALL_ORDERED_HASH_SET_MIN_CAPACITY, AllocationType::Young);
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfElements()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
        // Delete from an empty hash table
        let key1 = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !SmallOrderedHashSet::delete(isolate, set.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"!SmallOrderedHashSet::Delete(isolate, *set, *key1)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfElements()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"!set->HasKey(isolate, key1)"
        );
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::<Object>::from_direct_handle_smi(key1))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"1 == set->NumberOfElements()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"set->HasKey(isolate, key1)"
        );
        // Delete single existing key
        check!(
            SmallOrderedHashSet::delete(isolate, set.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"SmallOrderedHashSet::Delete(isolate, *set, *key1)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfElements()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"1 == set->NumberOfDeletedElements()"
        );
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"!set->HasKey(isolate, key1)"
        );
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::<Object>::from_direct_handle_smi(key1))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"1 == set->NumberOfElements()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"1 == set->NumberOfDeletedElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"set->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            factory as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            AllocationType::Young,
        ));
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"!set->HasKey(isolate, key2)"
        );
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::<Object>::from_direct_handle(key2))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfElements()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"1 == set->NumberOfDeletedElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"set->HasKey(isolate, key2)"
        );
        let key3 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::Old));
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"!set->HasKey(isolate, key3)"
        );
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::<Object>::from_direct_handle_symbol(key3))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            3,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"3 == set->NumberOfElements()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"1 == set->NumberOfDeletedElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"set->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"set->HasKey(isolate, key2)"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"set->HasKey(isolate, key3)"
        );
        // Delete multiple existing keys
        check!(
            SmallOrderedHashSet::delete(isolate, set.deref(), TaggedObject::from_tagged_impl(key1.deref_smi().base)),
            c"SmallOrderedHashSet::Delete(isolate, *set, *key1)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfElements()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfDeletedElements()"
        );
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"!set->HasKey(isolate, key1)"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"set->HasKey(isolate, key2)"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"set->HasKey(isolate, key3)"
        );
        check!(
            SmallOrderedHashSet::delete(isolate, set.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"SmallOrderedHashSet::Delete(isolate, *set, *key2)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"1 == set->NumberOfElements()"
        );
        check_eq!(
            3,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"3 == set->NumberOfDeletedElements()"
        );
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"!set->HasKey(isolate, key1)"
        );
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"!set->HasKey(isolate, key2)"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"set->HasKey(isolate, key3)"
        );
        check!(
            SmallOrderedHashSet::delete(isolate, set.deref(), TaggedObject::from_tagged_impl(key3.deref().base.base)),
            c"SmallOrderedHashSet::Delete(isolate, *set, *key3)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfElements()"
        );
        check_eq!(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"4 == set->NumberOfDeletedElements()"
        );
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"!set->HasKey(isolate, key1)"
        );
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"!set->HasKey(isolate, key2)"
        );
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"!set->HasKey(isolate, key3)"
        );
        // Delete non existent key from non new hash table
        check!(
            !SmallOrderedHashSet::delete(isolate, set.deref(), TaggedObject::from_tagged_impl(key3.deref().base.base)),
            c"!SmallOrderedHashSet::Delete(isolate, *set, *key3)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfElements()"
        );
        check_eq!(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"4 == set->NumberOfDeletedElements()"
        );
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"!set->HasKey(isolate, key1)"
        );
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"!set->HasKey(isolate, key2)"
        );
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"!set->HasKey(isolate, key3)"
        );
        // Delete non existent key from non empty hash table
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::<Object>::from_direct_handle_smi(key1))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"1 == set->NumberOfElements()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"set->HasKey(isolate, key1)"
        );
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"!set->HasKey(isolate, key2)"
        );
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"!set->HasKey(isolate, key3)"
        );
        check!(
            !SmallOrderedHashSet::delete(isolate, set.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"!SmallOrderedHashSet::Delete(isolate, *set, *key2)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"1 == set->NumberOfElements()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_smi(key1)
            ),
            c"set->HasKey(isolate, key1)"
        );
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle(key2)
            ),
            c"!set->HasKey(isolate, key2)"
        );
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_symbol(key3)
            ),
            c"!set->HasKey(isolate, key3)"
        );
    }
}

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DELETION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_set_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DELETION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedHashSetDeletionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedHashSetDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1085,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1085,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1085,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedHashSetDeletionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestSmallOrderedHashSetDeletionTest>>(TestFactoryImplVtable::<OrderedHashTableTestSmallOrderedHashSetDeletionTest>::new_ordered_hash_table_test_small_ordered_hash_set_deletion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedHashSetDeletionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DELETION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashSetDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashSetDeletionTestVtable {
        destroy: OrderedHashTableTestSmallOrderedHashSetDeletionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedHashSetDeletionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedHashSetDeletionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set = Factory::new_ordered_hash_set(factory);
        let key1 = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        set = OrderedHashSet::add_handle(isolate, set, DirectHandle::<Object>::from_direct_handle_js_object(key1))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(set));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"1 == set->NumberOfElements()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::has_key(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key1.deref().base.base)
            ),
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        let key2 = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        copy_hash_code(
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(key1),
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(key2),
        );
        // We shouldn't be able to delete the key!
        check!(
            !OrderedHashTable::<OrderedHashSet, 1>::delete(
                isolate,
                set.deref(),
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            ),
            c"!OrderedHashSet::Delete(isolate, *set, *key2)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(set));
        check_eq!(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"1 == set->NumberOfElements()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_DELETION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_hash_set_duplicate_hash_code_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_DELETION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedHashSetDuplicateHashCodeDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1204,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1204,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1204,
            ),
            UniquePtrOrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest>::new_ordered_hash_table_test_ordered_hash_set_duplicate_hash_code_deletion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_DELETION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTestVtable {
        destroy: OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedHashSetDuplicateHashCodeDeletionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            Factory::new_small_ordered_hash_set(factory, SMALL_ORDERED_HASH_SET_MIN_CAPACITY, AllocationType::Young);
        let key1 = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        set = SmallOrderedHashSet::add(isolate, set, DirectHandle::<Object>::from_direct_handle_js_object(key1))
            .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"1 == set->NumberOfElements()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_object(key1)
            ),
            c"set->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_with_null_proto(factory));
        copy_hash_code(
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(key1),
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(key2),
        );
        // We shouldn't be able to delete the key!
        check!(
            !SmallOrderedHashSet::delete(isolate, set.deref(), TaggedObject::from_tagged_impl(key2.deref().base.base)),
            c"!SmallOrderedHashSet::Delete(isolate, *set, *key2)"
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_hash_set(set));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"2 == set->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"1 == set->NumberOfElements()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(
                set.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>
            ),
            c"0 == set->NumberOfDeletedElements()"
        );
        check!(
            SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_object(key1)
            ),
            c"set->HasKey(isolate, key1)"
        );
        check!(
            !SmallOrderedHashSet::has_key(
                set.arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_object(key2)
            ),
            c"!set->HasKey(isolate, key2)"
        );
    }
}

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_DELETION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_small_ordered_hash_set_duplicate_hash_code_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_DELETION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedHashSetDuplicateHashCodeDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1231,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1231,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1231,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest>>(TestFactoryImplVtable::<OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest>::new_ordered_hash_table_test_small_ordered_hash_set_duplicate_hash_code_deletion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_DELETION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_HASH_SET_DUPLICATE_HASH_CODE_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTestVtable {
        destroy: OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedHashSetDuplicateHashCodeDeletionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashSetHandlerInsertionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedHashSetHandlerInsertionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::allocate(isolate, 4).to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle(set));
        // Add a new key.
        let key1 = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key::<1>(
                isolate,
                set,
                Handle::<Object>::from_handle::<Smi>(key1)
            ),
            c"!OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        set =
            OrderedHashSetHandler::add(isolate, set, DirectHandle::<Object>::from_handle_smi(key1)).to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle(set));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key::<1>(
                isolate,
                set,
                Handle::<Object>::from_handle::<Smi>(key1)
            ),
            c"OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        // Add existing key.
        set =
            OrderedHashSetHandler::add(isolate, set, DirectHandle::<Object>::from_handle_smi(key1)).to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle(set));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key::<1>(
                isolate,
                set,
                Handle::<Object>::from_handle::<Smi>(key1)
            ),
            c"OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        check!(SmallOrderedHashSet::is(DirectHandle::<HeapObject>::from_handle(set)), c"SmallOrderedHashSet::Is(set)");
        for i in 0..1024i32 {
            let key_i = DirectHandle::<Smi>::with_object_smi(Smi::from_int(i), isolate);
            set = OrderedHashSetHandler::add(isolate, set, DirectHandle::<Object>::from_direct_handle_smi(key_i))
                .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle(set));
            let mut j: i32 = 0;
            while j <= i {
                let key_j = Handle::<Smi>::with_object_smi(Smi::from_int(j), isolate);
                check!(
                    OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key::<1>(
                        isolate,
                        set,
                        Handle::<Object>::from_handle::<Smi>(key_j)
                    ),
                    c"OrderedHashSetHandler::HasKey(isolate, set, key_j)"
                );
                j += 1;
            }
        }
        check!(OrderedHashSet::is(DirectHandle::<HeapObject>::from_handle(set)), c"OrderedHashSet::Is(set)");
    }
}

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_HANDLER_INSERTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_hash_set_handler_insertion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_HANDLER_INSERTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedHashSetHandlerInsertionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedHashSetHandlerInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1258,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1258,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1258,
            ),
            UniquePtrOrderedHashTableTestOrderedHashSetHandlerInsertionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedHashSetHandlerInsertionTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedHashSetHandlerInsertionTest>::new_ordered_hash_table_test_ordered_hash_set_handler_insertion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedHashSetHandlerInsertionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_HANDLER_INSERTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_HANDLER_INSERTION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashSetHandlerInsertionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedHashSetHandlerInsertionTestVtable {
        destroy: OrderedHashTableTestOrderedHashSetHandlerInsertionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedHashSetHandlerInsertionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedHashSetHandlerInsertionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashMapHandlerInsertionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedHashMapHandlerInsertionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::allocate(isolate, 4).to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle(map));
        // Add a new key.
        let key1 = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        let value1 = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key::<2>(
                isolate,
                map,
                Handle::<Object>::from_handle::<Smi>(key1)
            ),
            c"!OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        map = OrderedHashMapHandler::add(
            isolate,
            map,
            DirectHandle::<Object>::from_handle_smi(key1),
            DirectHandle::<Object>::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle(map));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key::<2>(
                isolate,
                map,
                Handle::<Object>::from_handle::<Smi>(key1)
            ),
            c"OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        // Add existing key.
        map = OrderedHashMapHandler::add(
            isolate,
            map,
            DirectHandle::<Object>::from_handle_smi(key1),
            DirectHandle::<Object>::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle(map));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key::<2>(
                isolate,
                map,
                Handle::<Object>::from_handle::<Smi>(key1)
            ),
            c"OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        check!(SmallOrderedHashMap::is(DirectHandle::<HeapObject>::from_handle(map)), c"SmallOrderedHashMap::Is(map)");
        for i in 0..1024i32 {
            let key_i = DirectHandle::<Smi>::with_object_smi(Smi::from_int(i), isolate);
            let value_i = DirectHandle::<Smi>::with_object_smi(Smi::from_int(i), isolate);
            map = OrderedHashMapHandler::add(
                isolate,
                map,
                DirectHandle::<Object>::from_direct_handle_smi(key_i),
                DirectHandle::<Object>::from_direct_handle_smi(value_i),
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle(map));
            let mut j: i32 = 0;
            while j <= i {
                let key_j = Handle::<Smi>::with_object_smi(Smi::from_int(j), isolate);
                check!(
                    OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key::<2>(
                        isolate,
                        map,
                        Handle::<Object>::from_handle::<Smi>(key_j)
                    ),
                    c"OrderedHashMapHandler::HasKey(isolate, map, key_j)"
                );
                j += 1;
            }
        }
        check!(OrderedHashMap::is(DirectHandle::<HeapObject>::from_handle(map)), c"OrderedHashMap::Is(map)");
    }
}

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_HANDLER_INSERTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_hash_map_handler_insertion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_HANDLER_INSERTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedHashMapHandlerInsertionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedHashMapHandlerInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1291,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1291,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1291,
            ),
            UniquePtrOrderedHashTableTestOrderedHashMapHandlerInsertionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedHashMapHandlerInsertionTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedHashMapHandlerInsertionTest>::new_ordered_hash_table_test_ordered_hash_map_handler_insertion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedHashMapHandlerInsertionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_HANDLER_INSERTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_HANDLER_INSERTION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashMapHandlerInsertionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedHashMapHandlerInsertionTestVtable {
        destroy: OrderedHashTableTestOrderedHashMapHandlerInsertionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedHashMapHandlerInsertionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedHashMapHandlerInsertionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashSetHandlerDeletionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedHashSetHandlerDeletionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::allocate(isolate, 4).to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle(set));
        // Add a new key.
        let key1 = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key::<1>(
                isolate,
                set,
                Handle::<Object>::from_handle::<Smi>(key1)
            ),
            c"!OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        set =
            OrderedHashSetHandler::add(isolate, set, DirectHandle::<Object>::from_handle_smi(key1)).to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle(set));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key::<1>(
                isolate,
                set,
                Handle::<Object>::from_handle::<Smi>(key1)
            ),
            c"OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        // Add existing key.
        set =
            OrderedHashSetHandler::add(isolate, set, DirectHandle::<Object>::from_handle_smi(key1)).to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle(set));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key::<1>(
                isolate,
                set,
                Handle::<Object>::from_handle::<Smi>(key1)
            ),
            c"OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        check!(SmallOrderedHashSet::is(DirectHandle::<HeapObject>::from_handle(set)), c"SmallOrderedHashSet::Is(set)");
        // Remove a non-existing key.
        let key2 = Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate);
        OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::delete::<SmallOrderedHashSet, 0, 1>(
            isolate,
            set,
            DirectHandle::<Object>::from_handle_smi(key2),
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle(set));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key::<1>(
                isolate,
                set,
                Handle::<Object>::from_handle::<Smi>(key1)
            ),
            c"OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        check!(
            !OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key::<1>(
                isolate,
                set,
                Handle::<Object>::from_handle::<Smi>(key2)
            ),
            c"!OrderedHashSetHandler::HasKey(isolate, set, key2)"
        );
        check!(SmallOrderedHashSet::is(DirectHandle::<HeapObject>::from_handle(set)), c"SmallOrderedHashSet::Is(set)");
        // Remove an existing key.
        OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::delete::<SmallOrderedHashSet, 0, 1>(
            isolate,
            set,
            DirectHandle::<Object>::from_handle_smi(key1),
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle(set));
        check!(
            !OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::has_key::<1>(
                isolate,
                set,
                Handle::<Object>::from_handle::<Smi>(key1)
            ),
            c"!OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        check!(SmallOrderedHashSet::is(DirectHandle::<HeapObject>::from_handle(set)), c"SmallOrderedHashSet::Is(set)");
    }
}

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_HANDLER_DELETION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_hash_set_handler_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_HANDLER_DELETION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedHashSetHandlerDeletionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedHashSetHandlerDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1329,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1329,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1329,
            ),
            UniquePtrOrderedHashTableTestOrderedHashSetHandlerDeletionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedHashSetHandlerDeletionTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedHashSetHandlerDeletionTest>::new_ordered_hash_table_test_ordered_hash_set_handler_deletion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedHashSetHandlerDeletionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_HANDLER_DELETION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_SET_HANDLER_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashSetHandlerDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedHashSetHandlerDeletionTestVtable {
        destroy: OrderedHashTableTestOrderedHashSetHandlerDeletionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedHashSetHandlerDeletionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedHashSetHandlerDeletionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedHashMapHandlerDeletionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedHashMapHandlerDeletionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::allocate(isolate, 4).to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle(map));
        // Add a new key.
        let key1 = Handle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        let value1 = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        check!(
            !OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key::<2>(
                isolate,
                map,
                Handle::<Object>::from_handle::<Smi>(key1)
            ),
            c"!OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        map = OrderedHashMapHandler::add(
            isolate,
            map,
            DirectHandle::<Object>::from_handle_smi(key1),
            DirectHandle::<Object>::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle(map));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key::<2>(
                isolate,
                map,
                Handle::<Object>::from_handle::<Smi>(key1)
            ),
            c"OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        // Add existing key.
        map = OrderedHashMapHandler::add(
            isolate,
            map,
            DirectHandle::<Object>::from_handle_smi(key1),
            DirectHandle::<Object>::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle(map));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key::<2>(
                isolate,
                map,
                Handle::<Object>::from_handle::<Smi>(key1)
            ),
            c"OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        check!(SmallOrderedHashMap::is(DirectHandle::<HeapObject>::from_handle(map)), c"SmallOrderedHashMap::Is(map)");
        // Remove a non-existing key.
        let key2 = Handle::<Smi>::with_object_smi(Smi::from_int(2), isolate);
        OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::delete::<SmallOrderedHashMap, 0, 2>(
            isolate,
            map,
            DirectHandle::<Object>::from_handle_smi(key2),
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle(map));
        check!(
            OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key::<2>(
                isolate,
                map,
                Handle::<Object>::from_handle::<Smi>(key1)
            ),
            c"OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        check!(
            !OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key::<2>(
                isolate,
                map,
                Handle::<Object>::from_handle::<Smi>(key2)
            ),
            c"!OrderedHashMapHandler::HasKey(isolate, map, key2)"
        );
        check!(SmallOrderedHashMap::is(DirectHandle::<HeapObject>::from_handle(map)), c"SmallOrderedHashMap::Is(map)");
        // Remove an existing key.
        OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::delete::<SmallOrderedHashMap, 0, 2>(
            isolate,
            map,
            DirectHandle::<Object>::from_handle_smi(key1),
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle(map));
        check!(
            !OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::has_key::<2>(
                isolate,
                map,
                Handle::<Object>::from_handle::<Smi>(key1)
            ),
            c"!OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        check!(SmallOrderedHashMap::is(DirectHandle::<HeapObject>::from_handle(map)), c"SmallOrderedHashMap::Is(map)");
    }
}

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_HANDLER_DELETION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_hash_map_handler_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_HANDLER_DELETION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedHashMapHandlerDeletionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedHashMapHandlerDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1365,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1365,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1365,
            ),
            UniquePtrOrderedHashTableTestOrderedHashMapHandlerDeletionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedHashMapHandlerDeletionTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedHashMapHandlerDeletionTest>::new_ordered_hash_table_test_ordered_hash_map_handler_deletion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedHashMapHandlerDeletionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_HANDLER_DELETION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_HASH_MAP_HANDLER_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedHashMapHandlerDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedHashMapHandlerDeletionTestVtable {
        destroy: OrderedHashTableTestOrderedHashMapHandlerDeletionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedHashMapHandlerDeletionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedHashMapHandlerDeletionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryInsertionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedNameDictionaryInsertionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::allocate(isolate, 2, AllocationType::Young).to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"0 == dict->NumberOfElements()"
        );
        let key1 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        check!(
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle(key1),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"1 == dict->NumberOfElements()"
        );
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(0),
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let key2 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::Old));
        check!(
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle_symbol(key2),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfElements()"
        );
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(0),
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(1),
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key2.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
    }
}

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_INSERTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_insertion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_INSERTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedNameDictionaryInsertionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedNameDictionaryInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1404,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1404,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1404,
            ),
            UniquePtrOrderedHashTableTestOrderedNameDictionaryInsertionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedNameDictionaryInsertionTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedNameDictionaryInsertionTest>::new_ordered_hash_table_test_ordered_name_dictionary_insertion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedNameDictionaryInsertionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_INSERTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_INSERTION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionaryInsertionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionaryInsertionTestVtable {
        destroy: OrderedHashTableTestOrderedNameDictionaryInsertionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedNameDictionaryInsertionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedNameDictionaryInsertionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryFindEntryTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedNameDictionaryFindEntryTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::allocate(isolate, 2, AllocationType::Young).to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"0 == dict->NumberOfElements()"
        );
        let key1 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle(key1),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"1 == dict->NumberOfElements()"
        );
        let mut entry = OrderedNameDictionary::find_entry::<Isolate>(
            dict.arrow().arrow(),
            isolate,
            TaggedObject::from_tagged_impl(key1.deref().base.base),
        );
        let _cmp = cmp_eq_impl_internal_index(entry, InternalIndex::new(0));
        rt::check!(_cmp, v8_fatal, c"entry == InternalIndex(0)");
        check!(entry.is_found(), c"entry.is_found()");
        let key2 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::Old));
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle_symbol(key2),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfElements()"
        );
        entry = OrderedNameDictionary::find_entry::<Isolate>(
            dict.arrow().arrow(),
            isolate,
            TaggedObject::from_tagged_impl(key1.deref().base.base),
        );
        check!(entry.is_found(), c"entry.is_found()");
        let _cmp = cmp_eq_impl_internal_index(entry, InternalIndex::new(0));
        rt::check!(_cmp, v8_fatal, c"entry == InternalIndex(0)");
        entry = OrderedNameDictionary::find_entry::<Isolate>(
            dict.arrow().arrow(),
            isolate,
            TaggedObject::from_tagged_impl(key2.deref().base.base),
        );
        check!(entry.is_found(), c"entry.is_found()");
        let _cmp = cmp_eq_impl_internal_index(entry, InternalIndex::new(1));
        rt::check!(_cmp, v8_fatal, c"entry == InternalIndex(1)");
    }
}

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_FIND_ENTRY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_find_entry_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_FIND_ENTRY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedNameDictionaryFindEntryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedNameDictionaryFindEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1438,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1438,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1438,
            ),
            UniquePtrOrderedHashTableTestOrderedNameDictionaryFindEntryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedNameDictionaryFindEntryTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedNameDictionaryFindEntryTest>::new_ordered_hash_table_test_ordered_name_dictionary_find_entry_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedNameDictionaryFindEntryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_FIND_ENTRY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_FIND_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionaryFindEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionaryFindEntryTestVtable {
        destroy: OrderedHashTableTestOrderedNameDictionaryFindEntryTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedNameDictionaryFindEntryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedNameDictionaryFindEntryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::allocate(isolate, 2, AllocationType::Young).to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"0 == dict->NumberOfElements()"
        );
        let key1 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        check!(
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle(key1),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"1 == dict->NumberOfElements()"
        );
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(0),
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let mut entry = OrderedNameDictionary::find_entry::<Isolate>(
            dict.arrow().arrow(),
            isolate,
            TaggedObject::from_tagged_impl(key1.deref().base.base),
        );
        let mut found = DirectHandle::<Object>::with_object_object(
            OrderedNameDictionary::value_at(dict.arrow().arrow(), entry),
            isolate,
        );
        let _cmp = logging::cmp_eq_impl_object::<String>(found.deref_object(), value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *value");
        // Change the value
        let other_value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"baz".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        OrderedNameDictionary::value_at_put(
            dict.arrow().arrow(),
            entry,
            TaggedObject::from_tagged_impl(other_value.deref().base.base),
        );
        entry = OrderedNameDictionary::find_entry::<Isolate>(
            dict.arrow().arrow(),
            isolate,
            TaggedObject::from_tagged_impl(key1.deref().base.base),
        );
        found = direct_handle_tagged::<TaggedObject, Object>(
            OrderedNameDictionary::value_at(dict.arrow().arrow(), entry),
            isolate,
        );
        let _cmp = logging::cmp_eq_impl_object::<String>(found.deref_object(), other_value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *other_value");
        let key2 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::Old));
        check!(
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle_symbol(key2),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfElements()"
        );
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(0),
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(1),
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key2.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
        entry = OrderedNameDictionary::find_entry::<Isolate>(
            dict.arrow().arrow(),
            isolate,
            TaggedObject::from_tagged_impl(key1.deref().base.base),
        );
        found = direct_handle_tagged::<TaggedObject, Object>(
            OrderedNameDictionary::value_at(dict.arrow().arrow(), entry),
            isolate,
        );
        let _cmp = logging::cmp_eq_impl_object::<String>(found.deref_object(), other_value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *other_value");
        entry = OrderedNameDictionary::find_entry::<Isolate>(
            dict.arrow().arrow(),
            isolate,
            TaggedObject::from_tagged_impl(key2.deref().base.base),
        );
        found = direct_handle_tagged::<TaggedObject, Object>(
            OrderedNameDictionary::value_at(dict.arrow().arrow(), entry),
            isolate,
        );
        let _cmp = logging::cmp_eq_impl_object::<String>(found.deref_object(), value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *value");
        // Change the value
        OrderedNameDictionary::value_at_put(
            dict.arrow().arrow(),
            entry,
            TaggedObject::from_tagged_impl(other_value.deref().base.base),
        );
        entry = OrderedNameDictionary::find_entry::<Isolate>(
            dict.arrow().arrow(),
            isolate,
            TaggedObject::from_tagged_impl(key1.deref().base.base),
        );
        found = direct_handle_tagged::<TaggedObject, Object>(
            OrderedNameDictionary::value_at(dict.arrow().arrow(), entry),
            isolate,
        );
        let _cmp = logging::cmp_eq_impl_object::<String>(found.deref_object(), other_value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *other_value");
    }
}

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_VALUE_AT_AND_VALUE_AT_PUT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_value_at_and_value_at_put_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_VALUE_AT_AND_VALUE_AT_PUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedNameDictionaryValueAtAndValueAtPut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1478,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1478,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1478,
            ),
            UniquePtrOrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest>::new_ordered_hash_table_test_ordered_name_dictionary_value_at_and_value_at_put_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_VALUE_AT_AND_VALUE_AT_PUT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_VALUE_AT_AND_VALUE_AT_PUT_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTestVtable {
        destroy: OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedNameDictionaryValueAtAndValueAtPutTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::allocate(isolate, 2, AllocationType::Young).to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"0 == dict->NumberOfElements()"
        );
        let key1 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        check!(
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle(key1),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"1 == dict->NumberOfElements()"
        );
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(0),
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let mut entry = OrderedNameDictionary::find_entry::<Isolate>(
            dict.arrow().arrow(),
            isolate,
            TaggedObject::from_tagged_impl(key1.deref().base.base),
        );
        let mut found = OrderedNameDictionary::details_at(dict.arrow().arrow(), entry);
        let _cmp = cmp_eq_impl_smi_smi(PropertyDetails::empty(PropertyCellType::NoCell).as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"PropertyDetails::Empty().AsSmi() == found.AsSmi()");
        let other = PropertyDetails::with_kind(PropertyKind::Accessor, READ_ONLY, PropertyCellType::NoCell, 0);
        OrderedNameDictionary::details_at_put(dict.arrow().arrow(), entry, other);
        found = OrderedNameDictionary::details_at(dict.arrow().arrow(), entry);
        let _cmp = cmp_ne_impl_smi(PropertyDetails::empty(PropertyCellType::NoCell).as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = cmp_eq_impl_smi_smi(other.as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"other.AsSmi() == found.AsSmi()");
        let key2 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::Old));
        check!(
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle_symbol(key2),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfElements()"
        );
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(0),
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(1),
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key2.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
        entry = OrderedNameDictionary::find_entry::<Isolate>(
            dict.arrow().arrow(),
            isolate,
            TaggedObject::from_tagged_impl(key1.deref().base.base),
        );
        found = OrderedNameDictionary::details_at(dict.arrow().arrow(), entry);
        let _cmp = cmp_eq_impl_smi_smi(other.as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"other.AsSmi() == found.AsSmi()");
        let _cmp = cmp_ne_impl_smi(PropertyDetails::empty(PropertyCellType::NoCell).as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        entry = OrderedNameDictionary::find_entry::<Isolate>(
            dict.arrow().arrow(),
            isolate,
            TaggedObject::from_tagged_impl(key2.deref().base.base),
        );
        OrderedNameDictionary::details_at_put(dict.arrow().arrow(), entry, other);
        found = OrderedNameDictionary::details_at(dict.arrow().arrow(), entry);
        let _cmp = cmp_ne_impl_smi(PropertyDetails::empty(PropertyCellType::NoCell).as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = cmp_eq_impl_smi_smi(other.as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"other.AsSmi() == found.AsSmi()");
    }
}

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_DETAILS_AT_AND_DETAILS_AT_PUT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_details_at_and_details_at_put_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_DETAILS_AT_AND_DETAILS_AT_PUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedNameDictionaryDetailsAtAndDetailsAtPut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1539,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1539,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1539,
            ),
            UniquePtrOrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest>::new_ordered_hash_table_test_ordered_name_dictionary_details_at_and_details_at_put_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_DETAILS_AT_AND_DETAILS_AT_PUT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_DETAILS_AT_AND_DETAILS_AT_PUT_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTestVtable {
        destroy: OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedNameDictionaryDetailsAtAndDetailsAtPutTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = Factory::new_small_ordered_name_dictionary(
            factory,
            SMALL_ORDERED_HASH_MAP_MIN_CAPACITY,
            AllocationType::Young,
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"0 == dict->NumberOfElements()"
        );
        let key1 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        check!(
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle(key1),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"1 == dict->NumberOfElements()"
        );
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let key2 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::Old));
        check!(
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle_symbol(key2),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfElements()"
        );
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(1),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key2.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
    }
}

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_INSERTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_small_ordered_name_dictionary_insertion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_INSERTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryInsertionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedNameDictionaryInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1596,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1596,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1596,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryInsertionTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest>,
                >(TestFactoryImplVtable::<
                    OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest,
                >::new_ordered_hash_table_test_small_ordered_name_dictionary_insertion_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_INSERTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_INSERTION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedNameDictionaryInsertionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedNameDictionaryInsertionTestVtable {
        destroy: OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedNameDictionaryInsertionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = Factory::new_small_ordered_name_dictionary(
            factory,
            SMALL_ORDERED_HASH_MAP_MIN_CAPACITY,
            AllocationType::Young,
        );
        let value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        rt::local!(buf, [i8; 10]);
        for i in 0..SmallOrderedHashTable::MAX_CAPACITY {
            check_lt!(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
                c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)"
            );
            let key = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                Isolate::factory(isolate),
                basic_string_view::<i8, CharTraitsI8>::from_s(buf as *const i8),
            ));
            dict = SmallOrderedNameDictionary::add(
                isolate,
                dict,
                DirectHandle::<Name>::from_direct_handle(key),
                DirectHandle::<Object>::from_direct_handle(value),
                details,
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        }
        check_eq!(SmallOrderedHashTable::MAX_CAPACITY / SmallOrderedHashTable::LOAD_FACTOR, SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>), c"SmallOrderedNameDictionary::kMaxCapacity / SmallOrderedNameDictionary::kLoadFactor == dict->NumberOfBuckets()");
        let _cmp = cmp_eq_impl_i32(
            SmallOrderedHashTable::MAX_CAPACITY,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
        );
        rt::check!(_cmp, v8_fatal, c"SmallOrderedNameDictionary::kMaxCapacity == dict->NumberOfElements()");
        // This should overflow and fail.
        check!(
            SmallOrderedNameDictionary::add(
                isolate,
                dict,
                DirectHandle::<Name>::from_direct_handle(value),
                DirectHandle::<Object>::from_direct_handle(value),
                details
            )
            .base
            .is_null(),
            c"SmallOrderedNameDictionary::Add(isolate, dict, value, value, details) .is_null()"
        );
    }
}

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_INSERTION_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_small_ordered_name_dictionary_insertion_max_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_INSERTION_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedNameDictionaryInsertionMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1629,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1629,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1629,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest>>(TestFactoryImplVtable::<OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest>::new_ordered_hash_table_test_small_ordered_name_dictionary_insertion_max_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_INSERTION_MAX_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_INSERTION_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTestVtable {
        destroy: OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedNameDictionaryInsertionMaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = Factory::new_small_ordered_name_dictionary(
            factory,
            SMALL_ORDERED_HASH_MAP_MIN_CAPACITY,
            AllocationType::Young,
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"0 == dict->NumberOfElements()"
        );
        let key1 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        check!(
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle(key1),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"1 == dict->NumberOfElements()"
        );
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let entry = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
            dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            isolate,
            TaggedObject::from_tagged_impl(key1.deref().base.base),
        );
        check!(entry.is_found(), c"entry.is_found()");
        let key2 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::Old));
        check!(
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle_symbol(key2),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfElements()"
        );
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(1),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key2.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
    }
}

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_FIND_ENTRY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_small_ordered_name_dictionary_find_entry_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_FIND_ENTRY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedNameDictionaryFindEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1657,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1657,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1657,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest>,
                >(TestFactoryImplVtable::<
                    OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest,
                >::new_ordered_hash_table_test_small_ordered_name_dictionary_find_entry_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_FIND_ENTRY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_FIND_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTestVtable {
        destroy: OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedNameDictionaryFindEntryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = Factory::new_small_ordered_name_dictionary(
            factory,
            SMALL_ORDERED_HASH_MAP_MIN_CAPACITY,
            AllocationType::Young,
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"0 == dict->NumberOfElements()"
        );
        let key1 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        check!(
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle(key1),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"1 == dict->NumberOfElements()"
        );
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let mut entry = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
            dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            isolate,
            TaggedObject::from_tagged_impl(key1.deref().base.base),
        );
        let mut found = DirectHandle::<Object>::with_object_object(
            SmallOrderedNameDictionary::value_at(dict.arrow().arrow(), entry),
            isolate,
        );
        let _cmp = logging::cmp_eq_impl_object::<String>(found.deref_object(), value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *value");
        // Change the value
        let other_value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"baz".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        SmallOrderedNameDictionary::value_at_put(
            dict.arrow().arrow(),
            entry,
            TaggedObject::from_tagged_impl(other_value.deref().base.base),
        );
        entry = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
            dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            isolate,
            TaggedObject::from_tagged_impl(key1.deref().base.base),
        );
        found = direct_handle_tagged::<TaggedObject, Object>(
            SmallOrderedNameDictionary::value_at(dict.arrow().arrow(), entry),
            isolate,
        );
        let _cmp = logging::cmp_eq_impl_object::<String>(found.deref_object(), other_value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *other_value");
        let key2 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::Old));
        check!(
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle_symbol(key2),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfElements()"
        );
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(1),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key2.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
        entry = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
            dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            isolate,
            TaggedObject::from_tagged_impl(key1.deref().base.base),
        );
        found = direct_handle_tagged::<TaggedObject, Object>(
            SmallOrderedNameDictionary::value_at(dict.arrow().arrow(), entry),
            isolate,
        );
        let _cmp = logging::cmp_eq_impl_object::<String>(found.deref_object(), other_value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *other_value");
        entry = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
            dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            isolate,
            TaggedObject::from_tagged_impl(key2.deref().base.base),
        );
        found = direct_handle_tagged::<TaggedObject, Object>(
            SmallOrderedNameDictionary::value_at(dict.arrow().arrow(), entry),
            isolate,
        );
        let _cmp = logging::cmp_eq_impl_object::<String>(found.deref_object(), value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *value");
        // Change the value
        SmallOrderedNameDictionary::value_at_put(
            dict.arrow().arrow(),
            entry,
            TaggedObject::from_tagged_impl(other_value.deref().base.base),
        );
        entry = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
            dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            isolate,
            TaggedObject::from_tagged_impl(key1.deref().base.base),
        );
        found = direct_handle_tagged::<TaggedObject, Object>(
            SmallOrderedNameDictionary::value_at(dict.arrow().arrow(), entry),
            isolate,
        );
        let _cmp = logging::cmp_eq_impl_object::<String>(found.deref_object(), other_value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *other_value");
    }
}

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_VALUE_AT_AND_VALUE_AT_PUT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_small_ordered_name_dictionary_value_at_and_value_at_put_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_VALUE_AT_AND_VALUE_AT_PUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedNameDictionaryValueAtAndValueAtPut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1695,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1695,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1695,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest>>(TestFactoryImplVtable::<OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest>::new_ordered_hash_table_test_small_ordered_name_dictionary_value_at_and_value_at_put_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_VALUE_AT_AND_VALUE_AT_PUT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_VALUE_AT_AND_VALUE_AT_PUT_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTestVtable {
        destroy: OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedNameDictionaryValueAtAndValueAtPutTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = Factory::new_small_ordered_name_dictionary(
            factory,
            SMALL_ORDERED_HASH_MAP_MIN_CAPACITY,
            AllocationType::Young,
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"0 == dict->NumberOfElements()"
        );
        let key1 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        check!(
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle(key1),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"1 == dict->NumberOfElements()"
        );
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let mut entry = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
            dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            isolate,
            TaggedObject::from_tagged_impl(key1.deref().base.base),
        );
        let mut found = SmallOrderedNameDictionary::details_at(dict.arrow().arrow(), entry);
        let _cmp = cmp_eq_impl_smi_smi(PropertyDetails::empty(PropertyCellType::NoCell).as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"PropertyDetails::Empty().AsSmi() == found.AsSmi()");
        let other = PropertyDetails::with_kind(PropertyKind::Accessor, READ_ONLY, PropertyCellType::NoCell, 0);
        SmallOrderedNameDictionary::details_at_put(dict.arrow().arrow(), entry, other);
        found = SmallOrderedNameDictionary::details_at(dict.arrow().arrow(), entry);
        let _cmp = cmp_ne_impl_smi(PropertyDetails::empty(PropertyCellType::NoCell).as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = cmp_eq_impl_smi_smi(other.as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"other.AsSmi() == found.AsSmi()");
        let key2 = DirectHandle::<Symbol>::from_handle(Factory::new_symbol(factory, AllocationType::Old));
        check!(
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key2.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle_symbol(key2),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfElements()"
        );
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = cmp_eq_impl_internal_index(
            InternalIndex::new(1),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key2.deref().base.base),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
        entry = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
            dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            isolate,
            TaggedObject::from_tagged_impl(key1.deref().base.base),
        );
        found = SmallOrderedNameDictionary::details_at(dict.arrow().arrow(), entry);
        let _cmp = cmp_ne_impl_smi(PropertyDetails::empty(PropertyCellType::NoCell).as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = cmp_eq_impl_smi_smi(other.as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"other.AsSmi() == found.AsSmi()");
        entry = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
            dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            isolate,
            TaggedObject::from_tagged_impl(key2.deref().base.base),
        );
        SmallOrderedNameDictionary::details_at_put(dict.arrow().arrow(), entry, other);
        found = SmallOrderedNameDictionary::details_at(dict.arrow().arrow(), entry);
        let _cmp = cmp_ne_impl_smi(PropertyDetails::empty(PropertyCellType::NoCell).as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = cmp_eq_impl_smi_smi(other.as_smi(), found.as_smi());
        rt::check!(_cmp, v8_fatal, c"other.AsSmi() == found.AsSmi()");
    }
}

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_DETAILS_AT_AND_DETAILS_AT_PUT_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_small_ordered_name_dictionary_details_at_and_details_at_put_test_test_info()
{
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_DETAILS_AT_AND_DETAILS_AT_PUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1757,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1757,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1757,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest,
                        >::new_ordered_hash_table_test_small_ordered_name_dictionary_details_at_and_details_at_put_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_DETAILS_AT_AND_DETAILS_AT_PUT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_DETAILS_AT_AND_DETAILS_AT_PUT_TEST_VTABLE: rt::Const<
    (rt::VTable<OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTestVtable {
        destroy: OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedNameDictionaryDetailsAtAndDetailsAtPutTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = Factory::new_small_ordered_name_dictionary(
            factory,
            SMALL_ORDERED_HASH_MAP_MIN_CAPACITY,
            AllocationType::Young,
        );
        let value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        let _cmp =
            cmp_eq_impl_i32(PropertyArray::NO_HASH_SENTINEL, SmallOrderedNameDictionary::hash(dict.arrow().arrow()));
        rt::check!(_cmp, v8_fatal, c"PropertyArray::kNoHashSentinel == dict->Hash()");
        SmallOrderedNameDictionary::set_hash(dict.arrow().arrow(), 100);
        check_eq!(100, SmallOrderedNameDictionary::hash(dict.arrow().arrow()), c"100 == dict->Hash()");
        rt::local!(buf, [i8; 10]);
        for i in 0..SmallOrderedHashTable::MAX_CAPACITY {
            check_lt!(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
                c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)"
            );
            let key = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                Isolate::factory(isolate),
                basic_string_view::<i8, CharTraitsI8>::from_s(buf as *const i8),
            ));
            dict = SmallOrderedNameDictionary::add(
                isolate,
                dict,
                DirectHandle::<Name>::from_direct_handle(key),
                DirectHandle::<Object>::from_direct_handle(value),
                details,
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
            check_eq!(100, SmallOrderedNameDictionary::hash(dict.arrow().arrow()), c"100 == dict->Hash()");
        }
    }
}

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_SET_AND_MIGRATE_HASH_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_small_ordered_name_dictionary_set_and_migrate_hash_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_SET_AND_MIGRATE_HASH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedNameDictionarySetAndMigrateHash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1814,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1814,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1814,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest>>(TestFactoryImplVtable::<OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest>::new_ordered_hash_table_test_small_ordered_name_dictionary_set_and_migrate_hash_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_SET_AND_MIGRATE_HASH_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_SET_AND_MIGRATE_HASH_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTestVtable {
        destroy: OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedNameDictionarySetAndMigrateHashTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::allocate(isolate, 2, AllocationType::Young).to_handle_checked();
        let value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        let _cmp = cmp_eq_impl_i32(PropertyArray::NO_HASH_SENTINEL, OrderedNameDictionary::hash(dict.arrow().arrow()));
        rt::check!(_cmp, v8_fatal, c"PropertyArray::kNoHashSentinel == dict->Hash()");
        OrderedNameDictionary::set_hash(dict.arrow().arrow(), 100);
        check_eq!(100, OrderedNameDictionary::hash(dict.arrow().arrow()), c"100 == dict->Hash()");
        rt::local!(buf, [i8; 10]);
        let mut i: i32 = 0;
        while i <= 1024 {
            check_lt!(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
                c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)"
            );
            let key = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                Isolate::factory(isolate),
                basic_string_view::<i8, CharTraitsI8>::from_s(buf as *const i8),
            ));
            dict = OrderedNameDictionary::add(
                isolate,
                dict,
                DirectHandle::<Name>::from_direct_handle(key),
                DirectHandle::<Object>::from_direct_handle(value),
                details,
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
            check_eq!(100, OrderedNameDictionary::hash(dict.arrow().arrow()), c"100 == dict->Hash()");
            i += 1;
        }
    }
}

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_SET_AND_MIGRATE_HASH_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_set_and_migrate_hash_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_SET_AND_MIGRATE_HASH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedNameDictionarySetAndMigrateHash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1838,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1838,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1838,
            ),
            UniquePtrOrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest>::new_ordered_hash_table_test_ordered_name_dictionary_set_and_migrate_hash_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_SET_AND_MIGRATE_HASH_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_SET_AND_MIGRATE_HASH_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTestVtable {
        destroy: OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedNameDictionarySetAndMigrateHashTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut table = OrderedHashTableHandler::<SmallOrderedNameDictionary, OrderedNameDictionary>::allocate_small_ordered_name_dictionary(isolate, 4).to_handle_checked();
        check!(is_small_ordered_name_dictionary(table.deref_heap_object()), c"IsSmallOrderedNameDictionary(*table)");
        verify(isolate, DirectHandle::<HeapObject>::from_handle(table));
        // Add a new key.
        let value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let mut key = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        table = OrderedNameDictionaryHandler::add(
            isolate,
            table,
            DirectHandle::<Name>::from_direct_handle(key),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle(table));
        check!(is_small_ordered_name_dictionary(table.deref_heap_object()), c"IsSmallOrderedNameDictionary(*table)");
        check!(
            OrderedNameDictionaryHandler::find_entry(
                isolate,
                table.deref_heap_object(),
                <Tagged<Name>>::from_tagged::<String>(key.deref())
            )
            .is_found(),
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key) .is_found()"
        );
        rt::local!(buf, [i8; 10]);
        for i in 0..1024i32 {
            check_lt!(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
                c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)"
            );
            key = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                Isolate::factory(isolate),
                basic_string_view::<i8, CharTraitsI8>::from_s(buf as *const i8),
            ));
            table = OrderedNameDictionaryHandler::add(
                isolate,
                table,
                DirectHandle::<Name>::from_direct_handle(key),
                DirectHandle::<Object>::from_direct_handle(value),
                details,
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle(table));
            let mut j: i32 = 0;
            while j <= i {
                check_lt!(
                    0,
                    rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(j)),
                    c"0 < snprintf(buf, sizeof(buf), \"foo%d\", j)"
                );
                let key_j = DirectHandle::<Name>::from_handle_string(Factory::internalize_utf8_string(
                    Isolate::factory(isolate),
                    basic_string_view::<i8, CharTraitsI8>::from_s(buf as *const i8),
                ));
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
                    rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(j)),
                    c"0 < snprintf(buf, sizeof(buf), \"foo%d\", j)"
                );
                let key_j = DirectHandle::<Name>::from_handle_string(Factory::internalize_utf8_string(
                    Isolate::factory(isolate),
                    basic_string_view::<i8, CharTraitsI8>::from_s(buf as *const i8),
                ));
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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_HANDLER_INSERTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_handler_insertion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_HANDLER_INSERTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedNameDictionaryHandlerInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1861,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1861,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1861,
            ),
            UniquePtrOrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest>::new_ordered_hash_table_test_ordered_name_dictionary_handler_insertion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_HANDLER_INSERTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_HANDLER_INSERTION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTestVtable {
        destroy: OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedNameDictionaryHandlerInsertionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut table = OrderedHashTableHandler::<SmallOrderedNameDictionary, OrderedNameDictionary>::allocate_small_ordered_name_dictionary(isolate, 4).to_handle_checked();
        check!(is_small_ordered_name_dictionary(table.deref_heap_object()), c"IsSmallOrderedNameDictionary(*table)");
        verify(isolate, DirectHandle::<HeapObject>::from_handle(table));
        // Add a new key.
        let value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let key = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let key2 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"foo2".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        ));
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        table = OrderedNameDictionaryHandler::add(
            isolate,
            table,
            DirectHandle::<Name>::from_direct_handle(key),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle(table));
        check!(is_small_ordered_name_dictionary(table.deref_heap_object()), c"IsSmallOrderedNameDictionary(*table)");
        check!(
            OrderedNameDictionaryHandler::find_entry(
                isolate,
                table.deref_heap_object(),
                <Tagged<Name>>::from_tagged::<String>(key.deref())
            )
            .is_found(),
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key) .is_found()"
        );
        // Remove a non-existing key.
        OrderedHashTableHandler::<SmallOrderedNameDictionary, OrderedNameDictionary>::delete::<
            SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            { SmallOrderedNameDictionary::ENTRY_SIZE },
            3,
        >(isolate, table, DirectHandle::<Object>::from_direct_handle(key2));
        verify(isolate, DirectHandle::<HeapObject>::from_handle(table));
        check!(is_small_ordered_name_dictionary(table.deref_heap_object()), c"IsSmallOrderedNameDictionary(*table)");
        check!(
            OrderedNameDictionaryHandler::find_entry(
                isolate,
                table.deref_heap_object(),
                <Tagged<Name>>::from_tagged::<String>(key2.deref())
            )
            .is_not_found(),
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key2) .is_not_found()"
        );
        check!(
            OrderedNameDictionaryHandler::find_entry(
                isolate,
                table.deref_heap_object(),
                <Tagged<Name>>::from_tagged::<String>(key.deref())
            )
            .is_found(),
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key) .is_found()"
        );
        // Remove an existing key.
        OrderedHashTableHandler::<SmallOrderedNameDictionary, OrderedNameDictionary>::delete::<
            SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            { SmallOrderedNameDictionary::ENTRY_SIZE },
            3,
        >(isolate, table, DirectHandle::<Object>::from_direct_handle(key));
        verify(isolate, DirectHandle::<HeapObject>::from_handle(table));
        check!(is_small_ordered_name_dictionary(table.deref_heap_object()), c"IsSmallOrderedNameDictionary(*table)");
        check!(
            OrderedNameDictionaryHandler::find_entry(
                isolate,
                table.deref_heap_object(),
                <Tagged<Name>>::from_tagged::<String>(key.deref())
            )
            .is_not_found(),
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key) .is_not_found()"
        );
        check!(is_small_ordered_name_dictionary(table.deref_heap_object()), c"IsSmallOrderedNameDictionary(*table)");
    }
}

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_HANDLER_DELETION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_handler_deletion_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_HANDLER_DELETION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedNameDictionaryHandlerDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1911,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1911,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1911,
            ),
            UniquePtrOrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest>,
                >(TestFactoryImplVtable::<
                    OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest,
                >::new_ordered_hash_table_test_ordered_name_dictionary_handler_deletion_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_HANDLER_DELETION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_HANDLER_DELETION_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTestVtable {
        destroy: OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedNameDictionaryHandlerDeletionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionarySetEntryTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedNameDictionarySetEntryTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::allocate(isolate, 2, AllocationType::Young).to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"0 == dict->NumberOfElements()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_deleted_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"0 == dict->NumberOfDeletedElements()"
        );
        let key = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        check!(
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle(key),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"1 == dict->NumberOfElements()"
        );
        let mut entry = OrderedNameDictionary::find_entry::<Isolate>(
            dict.arrow().arrow(),
            isolate,
            TaggedObject::from_tagged_impl(key.deref().base.base),
        );
        let _cmp = cmp_eq_impl_internal_index(InternalIndex::new(0), entry);
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == entry");
        let mut found = DirectHandle::<Object>::with_object_object(
            OrderedNameDictionary::value_at(dict.arrow().arrow(), entry),
            isolate,
        );
        let _cmp = logging::cmp_eq_impl_object::<String>(found.deref_object(), value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *value");
        // Change the value
        let other_value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> { __data: c"baz".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let other_details = PropertyDetails::with_kind(PropertyKind::Accessor, READ_ONLY, PropertyCellType::NoCell, 0);
        OrderedNameDictionary::set_entry(
            dict.arrow().arrow(),
            entry,
            TaggedObject::from_tagged_impl(key.deref().base.base),
            TaggedObject::from_tagged_impl(other_value.deref().base.base),
            other_details,
        );
        entry = OrderedNameDictionary::find_entry::<Isolate>(
            dict.arrow().arrow(),
            isolate,
            TaggedObject::from_tagged_impl(key.deref().base.base),
        );
        let _cmp = cmp_eq_impl_internal_index(InternalIndex::new(0), entry);
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == entry");
        found = direct_handle_tagged::<TaggedObject, Object>(
            OrderedNameDictionary::value_at(dict.arrow().arrow(), entry),
            isolate,
        );
        let _cmp = logging::cmp_eq_impl_object::<String>(found.deref_object(), other_value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *other_value");
        found = direct_handle_tagged::<TaggedObject, Object>(
            OrderedHashTable::<OrderedNameDictionary, 3>::key_at::<
                { OrderedHashTable::<OrderedNameDictionary, 3>::ENTRY_SIZE },
            >(dict.arrow().arrow() as *mut OrderedHashTable<OrderedNameDictionary, 3>, entry),
            isolate,
        );
        let _cmp = logging::cmp_eq_impl_object::<String>(found.deref_object(), key.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *key");
        let found_details = OrderedNameDictionary::details_at(dict.arrow().arrow(), entry);
        let _cmp = cmp_eq_impl_smi_smi(found_details.as_smi(), other_details.as_smi());
        rt::check!(_cmp, v8_fatal, c"found_details.AsSmi() == other_details.AsSmi()");
    }
}

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_SET_ENTRY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_set_entry_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_SET_ENTRY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedNameDictionarySetEntryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedNameDictionarySetEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1953,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1953,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1953,
            ),
            UniquePtrOrderedHashTableTestOrderedNameDictionarySetEntryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedNameDictionarySetEntryTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedNameDictionarySetEntryTest>::new_ordered_hash_table_test_ordered_name_dictionary_set_entry_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedNameDictionarySetEntryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_SET_ENTRY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_SET_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionarySetEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionarySetEntryTestVtable {
        destroy: OrderedHashTableTestOrderedNameDictionarySetEntryTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedNameDictionarySetEntryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedNameDictionarySetEntryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = Factory::new_small_ordered_name_dictionary(
            factory,
            SMALL_ORDERED_HASH_MAP_MIN_CAPACITY,
            AllocationType::Young,
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"0 == dict->NumberOfElements()"
        );
        let key = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        check!(
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle(key),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"1 == dict->NumberOfElements()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_deleted_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"0 == dict->NumberOfDeletedElements()"
        );
        let mut entry = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
            dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            isolate,
            TaggedObject::from_tagged_impl(key.deref().base.base),
        );
        let _cmp = cmp_eq_impl_internal_index(InternalIndex::new(0), entry);
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == entry");
        let mut found = DirectHandle::<Object>::with_object_object(
            SmallOrderedNameDictionary::value_at(dict.arrow().arrow(), entry),
            isolate,
        );
        let _cmp = logging::cmp_eq_impl_object::<String>(found.deref_object(), value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *value");
        // Change the value
        let other_value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"baz".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let other_details = PropertyDetails::with_kind(PropertyKind::Accessor, READ_ONLY, PropertyCellType::NoCell, 0);
        SmallOrderedNameDictionary::set_entry(
            dict.arrow().arrow(),
            entry,
            TaggedObject::from_tagged_impl(key.deref().base.base),
            TaggedObject::from_tagged_impl(other_value.deref().base.base),
            other_details,
        );
        entry = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
            dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            isolate,
            TaggedObject::from_tagged_impl(key.deref().base.base),
        );
        let _cmp = cmp_eq_impl_internal_index(InternalIndex::new(0), entry);
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == entry");
        found = direct_handle_tagged::<TaggedObject, Object>(
            SmallOrderedNameDictionary::value_at(dict.arrow().arrow(), entry),
            isolate,
        );
        let _cmp = logging::cmp_eq_impl_object::<String>(found.deref_object(), other_value.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *other_value");
        found = direct_handle_tagged::<TaggedObject, Object>(
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::key_at::<{ SmallOrderedNameDictionary::KEY_INDEX }>(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                entry,
            ),
            isolate,
        );
        let _cmp = logging::cmp_eq_impl_object::<String>(found.deref_object(), key.deref());
        rt::check!(_cmp, v8_fatal, c"*found == *key");
        let found_details = SmallOrderedNameDictionary::details_at(dict.arrow().arrow(), entry);
        let _cmp = cmp_eq_impl_smi_smi(found_details.as_smi(), other_details.as_smi());
        rt::check!(_cmp, v8_fatal, c"found_details.AsSmi() == other_details.AsSmi()");
    }
}

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_SET_ENTRY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_small_ordered_name_dictionary_set_entry_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_SET_ENTRY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedNameDictionarySetEntryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedNameDictionarySetEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1997,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1997,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1997,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedNameDictionarySetEntryTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest>,
                >(TestFactoryImplVtable::<
                    OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest,
                >::new_ordered_hash_table_test_small_ordered_name_dictionary_set_entry_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_SET_ENTRY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_SET_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedNameDictionarySetEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedNameDictionarySetEntryTestVtable {
        destroy: OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedNameDictionarySetEntryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::allocate(isolate, 2, AllocationType::Young).to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"0 == dict->NumberOfElements()"
        );
        let mut key = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        check!(
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle(key),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
        check_eq!(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            1,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"1 == dict->NumberOfElements()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_deleted_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"0 == dict->NumberOfDeletedElements()"
        );
        let mut entry = OrderedNameDictionary::find_entry::<Isolate>(
            dict.arrow().arrow(),
            isolate,
            TaggedObject::from_tagged_impl(key.deref().base.base),
        );
        let _cmp = cmp_eq_impl_internal_index(InternalIndex::new(0), entry);
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == entry");
        dict = OrderedNameDictionary::delete_entry(isolate, dict, entry);
        entry = OrderedNameDictionary::find_entry::<Isolate>(
            dict.arrow().arrow(),
            isolate,
            TaggedObject::from_tagged_impl(key.deref().base.base),
        );
        check!(entry.is_not_found(), c"entry.is_not_found()");
        check_eq!(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"0 == dict->NumberOfElements()"
        );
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
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
                c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)"
            );
            key = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8>::from_s(buf as *const i8),
            ));
            dict = OrderedNameDictionary::add(
                isolate,
                dict,
                DirectHandle::<Name>::from_direct_handle(key),
                DirectHandle::<Object>::from_direct_handle(value),
                details,
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
        }
        check_eq!(
            100,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"100 == dict->NumberOfElements()"
        );
        // Initial dictionary has grown.
        check_eq!(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_deleted_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"0 == dict->NumberOfDeletedElements()"
        );
        for i in 0..100i32 {
            check_lt!(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
                c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)"
            );
            key = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8>::from_s(buf as *const i8),
            ));
            entry = OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key.deref().base.base),
            );
            dict = OrderedNameDictionary::delete_entry(isolate, dict, entry);
            verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(dict));
            entry = OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key.deref().base.base),
            );
            check!(entry.is_not_found(), c"entry.is_not_found()");
        }
        check_eq!(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"0 == dict->NumberOfElements()"
        );
        // Dictionary shrunk again.
        check_eq!(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_deleted_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"0 == dict->NumberOfDeletedElements()"
        );
    }
}

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_DELETE_ENTRY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_ordered_name_dictionary_delete_entry_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_DELETE_ENTRY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestOrderedNameDictionaryDeleteEntryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OrderedNameDictionaryDeleteEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2040,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2040,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2040,
            ),
            UniquePtrOrderedHashTableTestOrderedNameDictionaryDeleteEntryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest>>(TestFactoryImplVtable::<OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest>::new_ordered_hash_table_test_ordered_name_dictionary_delete_entry_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_DELETE_ENTRY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ORDERED_NAME_DICTIONARY_DELETE_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestOrderedNameDictionaryDeleteEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestOrderedNameDictionaryDeleteEntryTestVtable {
        destroy: OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestOrderedNameDictionaryDeleteEntryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = Factory::new_small_ordered_name_dictionary(
            factory,
            SMALL_ORDERED_HASH_MAP_MIN_CAPACITY,
            AllocationType::Young,
        );
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"0 == dict->NumberOfElements()"
        );
        let mut key = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let value = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        check!(
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key).is_not_found()"
        );
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        dict = SmallOrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle(key),
            DirectHandle::<Object>::from_direct_handle(value),
            details,
        )
        .to_handle_checked();
        verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        check_eq!(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"2 == dict->NumberOfBuckets()"
        );
        check_eq!(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"1 == dict->NumberOfElements()"
        );
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_deleted_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"0 == dict->NumberOfDeletedElements()"
        );
        let mut entry = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
            dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            isolate,
            TaggedObject::from_tagged_impl(key.deref().base.base),
        );
        let _cmp = cmp_eq_impl_internal_index(InternalIndex::new(0), entry);
        rt::check!(_cmp, v8_fatal, c"InternalIndex(0) == entry");
        dict = SmallOrderedNameDictionary::delete_entry(isolate, dict, entry);
        entry = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
            dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            isolate,
            TaggedObject::from_tagged_impl(key.deref().base.base),
        );
        check!(entry.is_not_found(), c"entry.is_not_found()");
        rt::local!(buf, [i8; 10]);
        // Make sure we grow at least once.
        let _cmp = cmp_lt_impl(
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::capacity(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            SmallOrderedHashTable::MAX_CAPACITY,
        );
        rt::check!(_cmp, v8_fatal, c"dict->Capacity() < SmallOrderedNameDictionary::kMaxCapacity");
        for i in 0..SmallOrderedHashTable::MAX_CAPACITY {
            check_lt!(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
                c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)"
            );
            key = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8>::from_s(buf as *const i8),
            ));
            dict = SmallOrderedNameDictionary::add(
                isolate,
                dict,
                DirectHandle::<Name>::from_direct_handle(key),
                DirectHandle::<Object>::from_direct_handle(value),
                details,
            )
            .to_handle_checked();
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
        }
        let _cmp = cmp_eq_impl_i32(
            SmallOrderedHashTable::MAX_CAPACITY,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
        );
        rt::check!(_cmp, v8_fatal, c"SmallOrderedNameDictionary::kMaxCapacity == dict->NumberOfElements()");
        // Dictionary has grown.
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_deleted_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"0 == dict->NumberOfDeletedElements()"
        );
        for i in 0..SmallOrderedHashTable::MAX_CAPACITY {
            check_lt!(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
                c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)"
            );
            key = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8>::from_s(buf as *const i8),
            ));
            entry = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key.deref().base.base),
            );
            dict = SmallOrderedNameDictionary::delete_entry(isolate, dict, entry);
            verify(isolate, DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(dict));
            entry = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                dict.arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key.deref().base.base),
            );
            check!(entry.is_not_found(), c"entry.is_not_found()");
        }
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"0 == dict->NumberOfElements()"
        );
        // Dictionary shrunk.
        check_eq!(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_deleted_elements(
                dict.arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
            ),
            c"0 == dict->NumberOfDeletedElements()"
        );
    }
}

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_DELETE_ENTRY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_small_ordered_name_dictionary_delete_entry_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_DELETE_ENTRY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallOrderedNameDictionaryDeleteEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2101,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2101,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2101,
            ),
            UniquePtrOrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest>>(TestFactoryImplVtable::<OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest>::new_ordered_hash_table_test_small_ordered_name_dictionary_delete_entry_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_DELETE_ENTRY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_SMALL_ORDERED_NAME_DICTIONARY_DELETE_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTestVtable {
        destroy: OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestSmallOrderedNameDictionaryDeleteEntryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn test_empty_ordered_hash_table_ordered_hash_map(
    isolate: *mut Isolate,
    factory: *mut Factory,
    mut table: Handle<OrderedHashMap>,
) {
    check_eq!(
        0,
        OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
        ),
        c"0 == table->NumberOfElements()"
    );
    let details = PropertyDetails::empty(PropertyCellType::NoCell);
    let key1 = Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"key1".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    );
    let value1 = Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"value1".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    );
    table = add(isolate, table, key1, value1, details);
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(table));
    check_eq!(
        1,
        OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
        ),
        c"1 == table->NumberOfElements()"
    );
    check!(
        has_key::<OrderedHashMap, 2>(isolate, table, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        c"HasKey(isolate, table, *key1)"
    );
    let key2 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"key2".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    );
    let value2 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"value2".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    );
    check!(
        !has_key::<OrderedHashMap, 2>(isolate, table, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        c"!HasKey(isolate, table, *key2)"
    );
    table = add(isolate, table, key2, value2, details);
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(table));
    check_eq!(
        2,
        OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
        ),
        c"2 == table->NumberOfElements()"
    );
    check!(
        has_key::<OrderedHashMap, 2>(isolate, table, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        c"HasKey(isolate, table, *key1)"
    );
    check!(
        has_key::<OrderedHashMap, 2>(isolate, table, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        c"HasKey(isolate, table, *key2)"
    );
    let key3 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"key3".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    );
    let value3 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"value3".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    );
    check!(
        !has_key::<OrderedHashMap, 2>(isolate, table, TaggedObject::from_tagged_impl(key3.deref().base.base)),
        c"!HasKey(isolate, table, *key3)"
    );
    table = add(isolate, table, key3, value3, details);
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(table));
    check_eq!(
        3,
        OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
        ),
        c"3 == table->NumberOfElements()"
    );
    check!(
        has_key::<OrderedHashMap, 2>(isolate, table, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        c"HasKey(isolate, table, *key1)"
    );
    check!(
        has_key::<OrderedHashMap, 2>(isolate, table, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        c"HasKey(isolate, table, *key2)"
    );
    check!(
        has_key::<OrderedHashMap, 2>(isolate, table, TaggedObject::from_tagged_impl(key3.deref().base.base)),
        c"HasKey(isolate, table, *key3)"
    );
    let key4 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"key4".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    );
    let value4 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"value4".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    );
    check!(
        !has_key::<OrderedHashMap, 2>(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"!HasKey(isolate, table, *key4)"
    );
    table = delete::<OrderedHashMap, 2>(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base));
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(table));
    check_eq!(
        3,
        OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
        ),
        c"3 == table->NumberOfElements()"
    );
    check_eq!(
        0,
        OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
        ),
        c"0 == table->NumberOfDeletedElements()"
    );
    check!(
        !has_key::<OrderedHashMap, 2>(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"!HasKey(isolate, table, *key4)"
    );
    table = add(isolate, table, key4, value4, details);
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(table));
    check_eq!(
        4,
        OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
        ),
        c"4 == table->NumberOfElements()"
    );
    check_eq!(
        0,
        OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
        ),
        c"0 == table->NumberOfDeletedElements()"
    );
    check!(
        has_key::<OrderedHashMap, 2>(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"HasKey(isolate, table, *key4)"
    );
    check!(
        has_key::<OrderedHashMap, 2>(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"HasKey(isolate, table, *key4)"
    );
    table = delete::<OrderedHashMap, 2>(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base));
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_map(table));
    check_eq!(
        3,
        OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
        ),
        c"3 == table->NumberOfElements()"
    );
    check_eq!(
        1,
        OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
        ),
        c"1 == table->NumberOfDeletedElements()"
    );
    check!(
        !has_key::<OrderedHashMap, 2>(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"!HasKey(isolate, table, *key4)"
    );
}

pub unsafe fn test_empty_ordered_hash_table_ordered_hash_set(
    isolate: *mut Isolate,
    factory: *mut Factory,
    mut table: Handle<OrderedHashSet>,
) {
    check_eq!(
        0,
        OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
        ),
        c"0 == table->NumberOfElements()"
    );
    let details = PropertyDetails::empty(PropertyCellType::NoCell);
    let key1 = Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"key1".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    );
    let value1 = Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"value1".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    );
    table = add_ordered_hash_set(isolate, table, key1, value1, details);
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(table));
    check_eq!(
        1,
        OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
        ),
        c"1 == table->NumberOfElements()"
    );
    check!(
        has_key::<OrderedHashSet, 1>(isolate, table, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        c"HasKey(isolate, table, *key1)"
    );
    let key2 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"key2".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    );
    let value2 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"value2".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    );
    check!(
        !has_key::<OrderedHashSet, 1>(isolate, table, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        c"!HasKey(isolate, table, *key2)"
    );
    table = add_ordered_hash_set(isolate, table, key2, value2, details);
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(table));
    check_eq!(
        2,
        OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
        ),
        c"2 == table->NumberOfElements()"
    );
    check!(
        has_key::<OrderedHashSet, 1>(isolate, table, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        c"HasKey(isolate, table, *key1)"
    );
    check!(
        has_key::<OrderedHashSet, 1>(isolate, table, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        c"HasKey(isolate, table, *key2)"
    );
    let key3 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"key3".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    );
    let value3 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"value3".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    );
    check!(
        !has_key::<OrderedHashSet, 1>(isolate, table, TaggedObject::from_tagged_impl(key3.deref().base.base)),
        c"!HasKey(isolate, table, *key3)"
    );
    table = add_ordered_hash_set(isolate, table, key3, value3, details);
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(table));
    check_eq!(
        3,
        OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
        ),
        c"3 == table->NumberOfElements()"
    );
    check!(
        has_key::<OrderedHashSet, 1>(isolate, table, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        c"HasKey(isolate, table, *key1)"
    );
    check!(
        has_key::<OrderedHashSet, 1>(isolate, table, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        c"HasKey(isolate, table, *key2)"
    );
    check!(
        has_key::<OrderedHashSet, 1>(isolate, table, TaggedObject::from_tagged_impl(key3.deref().base.base)),
        c"HasKey(isolate, table, *key3)"
    );
    let key4 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"key4".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    );
    let value4 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"value4".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    );
    check!(
        !has_key::<OrderedHashSet, 1>(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"!HasKey(isolate, table, *key4)"
    );
    table = delete::<OrderedHashSet, 1>(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base));
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(table));
    check_eq!(
        3,
        OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
        ),
        c"3 == table->NumberOfElements()"
    );
    check_eq!(
        0,
        OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
        ),
        c"0 == table->NumberOfDeletedElements()"
    );
    check!(
        !has_key::<OrderedHashSet, 1>(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"!HasKey(isolate, table, *key4)"
    );
    table = add_ordered_hash_set(isolate, table, key4, value4, details);
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(table));
    check_eq!(
        4,
        OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
        ),
        c"4 == table->NumberOfElements()"
    );
    check_eq!(
        0,
        OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
        ),
        c"0 == table->NumberOfDeletedElements()"
    );
    check!(
        has_key::<OrderedHashSet, 1>(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"HasKey(isolate, table, *key4)"
    );
    check!(
        has_key::<OrderedHashSet, 1>(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"HasKey(isolate, table, *key4)"
    );
    table = delete::<OrderedHashSet, 1>(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base));
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_hash_set(table));
    check_eq!(
        3,
        OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
        ),
        c"3 == table->NumberOfElements()"
    );
    check_eq!(
        1,
        OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
        ),
        c"1 == table->NumberOfDeletedElements()"
    );
    check!(
        !has_key::<OrderedHashSet, 1>(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"!HasKey(isolate, table, *key4)"
    );
}

pub unsafe fn test_empty_ordered_hash_table_ordered_name_dictionary(
    isolate: *mut Isolate,
    factory: *mut Factory,
    mut table: Handle<OrderedNameDictionary>,
) {
    check_eq!(
        0,
        OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
        ),
        c"0 == table->NumberOfElements()"
    );
    let details = PropertyDetails::empty(PropertyCellType::NoCell);
    let key1 = Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"key1".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    );
    let value1 = Factory::internalize_utf8_string(
        Isolate::factory(isolate),
        basic_string_view::<i8, CharTraitsI8> { __data: c"value1".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    );
    table = add_ordered_name_dictionary(isolate, table, key1, value1, details);
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(table));
    check_eq!(
        1,
        OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
        ),
        c"1 == table->NumberOfElements()"
    );
    check!(
        has_key_ordered_name_dictionary(isolate, table, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        c"HasKey(isolate, table, *key1)"
    );
    let key2 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"key2".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    );
    let value2 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"value2".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    );
    check!(
        !has_key_ordered_name_dictionary(isolate, table, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        c"!HasKey(isolate, table, *key2)"
    );
    table = add_ordered_name_dictionary(isolate, table, key2, value2, details);
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(table));
    check_eq!(
        2,
        OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
        ),
        c"2 == table->NumberOfElements()"
    );
    check!(
        has_key_ordered_name_dictionary(isolate, table, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        c"HasKey(isolate, table, *key1)"
    );
    check!(
        has_key_ordered_name_dictionary(isolate, table, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        c"HasKey(isolate, table, *key2)"
    );
    let key3 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"key3".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    );
    let value3 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"value3".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    );
    check!(
        !has_key_ordered_name_dictionary(isolate, table, TaggedObject::from_tagged_impl(key3.deref().base.base)),
        c"!HasKey(isolate, table, *key3)"
    );
    table = add_ordered_name_dictionary(isolate, table, key3, value3, details);
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(table));
    check_eq!(
        3,
        OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
        ),
        c"3 == table->NumberOfElements()"
    );
    check!(
        has_key_ordered_name_dictionary(isolate, table, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        c"HasKey(isolate, table, *key1)"
    );
    check!(
        has_key_ordered_name_dictionary(isolate, table, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        c"HasKey(isolate, table, *key2)"
    );
    check!(
        has_key_ordered_name_dictionary(isolate, table, TaggedObject::from_tagged_impl(key3.deref().base.base)),
        c"HasKey(isolate, table, *key3)"
    );
    let key4 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"key4".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    );
    let value4 = Factory::internalize_utf8_string(
        factory,
        basic_string_view::<i8, CharTraitsI8> { __data: c"value4".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    );
    check!(
        !has_key_ordered_name_dictionary(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"!HasKey(isolate, table, *key4)"
    );
    table = delete_ordered_name_dictionary(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base));
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(table));
    check_eq!(
        3,
        OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
        ),
        c"3 == table->NumberOfElements()"
    );
    check_eq!(
        0,
        OrderedHashTable::<OrderedNameDictionary, 3>::number_of_deleted_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
        ),
        c"0 == table->NumberOfDeletedElements()"
    );
    check!(
        !has_key_ordered_name_dictionary(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"!HasKey(isolate, table, *key4)"
    );
    table = add_ordered_name_dictionary(isolate, table, key4, value4, details);
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(table));
    check_eq!(
        4,
        OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
        ),
        c"4 == table->NumberOfElements()"
    );
    check_eq!(
        0,
        OrderedHashTable::<OrderedNameDictionary, 3>::number_of_deleted_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
        ),
        c"0 == table->NumberOfDeletedElements()"
    );
    check!(
        has_key_ordered_name_dictionary(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"HasKey(isolate, table, *key4)"
    );
    check!(
        has_key_ordered_name_dictionary(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"HasKey(isolate, table, *key4)"
    );
    table = delete_ordered_name_dictionary(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base));
    verify(isolate, DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(table));
    check_eq!(
        3,
        OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
        ),
        c"3 == table->NumberOfElements()"
    );
    check_eq!(
        1,
        OrderedHashTable::<OrderedNameDictionary, 3>::number_of_deleted_elements(
            table.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
        ),
        c"1 == table->NumberOfDeletedElements()"
    );
    check!(
        !has_key_ordered_name_dictionary(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"!HasKey(isolate, table, *key4)"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestZeroSizeOrderedHashMapTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestZeroSizeOrderedHashMapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let ro_roots = ReadOnlyRoots::from_isolate(isolate);
        let key1 = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        let value1 = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        let empty = Handle::<OrderedHashMap>::with_object(
            <Tagged<OrderedHashMap>>::from_tagged_read_only(ro_roots.empty_ordered_hash_map()),
            isolate,
        );
        let mut map = empty;
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"0 == map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"0 == map->NumberOfElements()"
        );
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
        check_lt!(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"0 < map->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"0 == map->NumberOfElements()"
        );
        let mut map = empty;
        check!(
            OrderedHashTable::<OrderedHashMap, 2>::find_entry::<
                { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
            >(
                map.arrow().arrow() as *mut OrderedHashTable<OrderedHashMap, 2>,
                isolate,
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            )
            .is_not_found(),
            c"map->FindEntry(isolate, *key1).is_not_found()"
        );
        test_empty_ordered_hash_table_ordered_hash_map(isolate, factory, map);
        let mut map = empty;
        map = OrderedHashMap::add(
            isolate,
            map,
            DirectHandle::<Object>::from_direct_handle_smi(key1),
            DirectHandle::<Object>::from_direct_handle_smi(value1),
        )
        .to_handle_checked();
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(
                map.arrow().arrow() as *const OrderedHashTable<OrderedHashMap, 2>
            ),
            c"1 == map->NumberOfElements()"
        );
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
        map = OrderedHashMap::rehash::<Handle<OrderedHashMap>, MaybeHandle<OrderedHashMap>>(isolate, map)
            .to_handle_checked();
        test_empty_ordered_hash_table_ordered_hash_map(isolate, factory, map);
        let mut map = empty;
        map = OrderedHashTable::<OrderedHashMap, 2>::shrink(isolate, map);
        test_empty_ordered_hash_table_ordered_hash_map(isolate, factory, map);
        let mut map = empty;
        OrderedHashTable::<OrderedHashMap, 2>::delete(
            isolate,
            map.deref(),
            TaggedObject::from_tagged_impl(key1.deref_smi().base),
        );
        test_empty_ordered_hash_table_ordered_hash_map(isolate, factory, map);
    }
}

pub static ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_HASH_MAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_zero_size_ordered_hash_map_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_HASH_MAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestZeroSizeOrderedHashMapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ZeroSizeOrderedHashMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2219,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2219,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2219,
            ),
            UniquePtrOrderedHashTableTestZeroSizeOrderedHashMapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestZeroSizeOrderedHashMapTest>>(TestFactoryImplVtable::<OrderedHashTableTestZeroSizeOrderedHashMapTest>::new_ordered_hash_table_test_zero_size_ordered_hash_map_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestZeroSizeOrderedHashMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_HASH_MAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_HASH_MAP_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestZeroSizeOrderedHashMapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestZeroSizeOrderedHashMapTestVtable {
        destroy: OrderedHashTableTestZeroSizeOrderedHashMapTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestZeroSizeOrderedHashMapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestZeroSizeOrderedHashMapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestZeroSizeOrderedHashSetTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestZeroSizeOrderedHashSetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let ro_roots = ReadOnlyRoots::from_isolate(isolate);
        let key1 = DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        DirectHandle::<Smi>::with_object_smi(Smi::from_int(1), isolate);
        let empty = Handle::<OrderedHashSet>::with_object(
            <Tagged<OrderedHashSet>>::from_tagged_read_only(ro_roots.empty_ordered_hash_set()),
            isolate,
        );
        let mut set = empty;
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"0 == set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"0 == set->NumberOfElements()"
        );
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
        check_lt!(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"0 < set->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"0 == set->NumberOfElements()"
        );
        let mut set = empty;
        check!(
            OrderedHashTable::<OrderedHashSet, 1>::find_entry::<
                { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
                { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
            >(
                set.arrow().arrow() as *mut OrderedHashTable<OrderedHashSet, 1>,
                isolate,
                TaggedObject::from_tagged_impl(key1.deref_smi().base)
            )
            .is_not_found(),
            c"set->FindEntry(isolate, *key1).is_not_found()"
        );
        test_empty_ordered_hash_table_ordered_hash_set(isolate, factory, set);
        let mut set = empty;
        set = OrderedHashSet::add_handle(isolate, set, DirectHandle::<Object>::from_direct_handle_smi(key1))
            .to_handle_checked();
        check_eq!(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(
                set.arrow().arrow() as *const OrderedHashTable<OrderedHashSet, 1>
            ),
            c"1 == set->NumberOfElements()"
        );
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
        set = OrderedHashSet::rehash::<Handle<OrderedHashSet>, MaybeHandle<OrderedHashSet>>(isolate, set)
            .to_handle_checked();
        test_empty_ordered_hash_table_ordered_hash_set(isolate, factory, set);
        let mut set = empty;
        set = OrderedHashTable::<OrderedHashSet, 1>::shrink(isolate, set);
        test_empty_ordered_hash_table_ordered_hash_set(isolate, factory, set);
        let mut set = empty;
        OrderedHashTable::<OrderedHashSet, 1>::delete(
            isolate,
            set.deref(),
            TaggedObject::from_tagged_impl(key1.deref_smi().base),
        );
        test_empty_ordered_hash_table_ordered_hash_set(isolate, factory, set);
    }
}

pub static ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_HASH_SET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_zero_size_ordered_hash_set_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_HASH_SET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestZeroSizeOrderedHashSetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ZeroSizeOrderedHashSet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2293,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2293,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2293,
            ),
            UniquePtrOrderedHashTableTestZeroSizeOrderedHashSetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestZeroSizeOrderedHashSetTest>>(TestFactoryImplVtable::<OrderedHashTableTestZeroSizeOrderedHashSetTest>::new_ordered_hash_table_test_zero_size_ordered_hash_set_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestZeroSizeOrderedHashSetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_HASH_SET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_HASH_SET_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestZeroSizeOrderedHashSetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestZeroSizeOrderedHashSetTestVtable {
        destroy: OrderedHashTableTestZeroSizeOrderedHashSetTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestZeroSizeOrderedHashSetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestZeroSizeOrderedHashSetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTestZeroSizeOrderedNameDictionaryTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl OrderedHashTableTestZeroSizeOrderedNameDictionaryTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let ro_roots = ReadOnlyRoots::from_isolate(isolate);
        let key1 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"key1".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        ));
        let value1 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"value1".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        ));
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        let empty = Handle::<OrderedNameDictionary>::with_object(
            <Tagged<OrderedNameDictionary>>::from_tagged_read_only(ro_roots.empty_ordered_property_dictionary()),
            isolate,
        );
        let mut dict = empty;
        check_eq!(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"0 == dict->NumberOfBuckets()"
        );
        check_eq!(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"0 == dict->NumberOfElements()"
        );
        check!(
            !has_key_ordered_name_dictionary(isolate, dict, TaggedObject::from_tagged_impl(key1.deref().base.base)),
            c"!HasKey(isolate, dict, *key1)"
        );
        test_empty_ordered_hash_table_ordered_name_dictionary(isolate, factory, dict);
        let mut dict = empty;
        check!(
            OrderedNameDictionary::find_entry::<Isolate>(
                dict.arrow().arrow(),
                isolate,
                TaggedObject::from_tagged_impl(key1.deref().base.base)
            )
            .is_not_found(),
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        test_empty_ordered_hash_table_ordered_name_dictionary(isolate, factory, dict);
        let mut dict = empty;
        dict = OrderedNameDictionary::add(
            isolate,
            dict,
            DirectHandle::<Name>::from_direct_handle(key1),
            DirectHandle::<Object>::from_direct_handle(value1),
            details,
        )
        .to_handle_checked();
        check_eq!(
            1,
            OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
                dict.arrow().arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
            c"1 == dict->NumberOfElements()"
        );
        check!(
            has_key_ordered_name_dictionary(isolate, dict, TaggedObject::from_tagged_impl(key1.deref().base.base)),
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

pub static ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_NAME_DICTIONARY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ordered_hash_table_test_zero_size_ordered_name_dictionary_test_test_info() {
    *ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_NAME_DICTIONARY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrOrderedHashTableTestZeroSizeOrderedNameDictionaryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ZeroSizeOrderedNameDictionary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2368,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2368,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2368,
            ),
            UniquePtrOrderedHashTableTestZeroSizeOrderedNameDictionaryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<OrderedHashTableTestZeroSizeOrderedNameDictionaryTest>>(TestFactoryImplVtable::<OrderedHashTableTestZeroSizeOrderedNameDictionaryTest>::new_ordered_hash_table_test_zero_size_ordered_name_dictionary_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTestZeroSizeOrderedNameDictionaryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_NAME_DICTIONARY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
}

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

pub static ORDERED_HASH_TABLE_TEST_ZERO_SIZE_ORDERED_NAME_DICTIONARY_TEST_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTestZeroSizeOrderedNameDictionaryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTestZeroSizeOrderedNameDictionaryTestVtable {
        destroy: OrderedHashTableTestZeroSizeOrderedNameDictionaryTest::destroy,
        delete: |p0| unsafe {
            OrderedHashTableTestZeroSizeOrderedNameDictionaryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: OrderedHashTableTestZeroSizeOrderedNameDictionaryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
