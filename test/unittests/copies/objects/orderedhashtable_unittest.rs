// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/orderedhashtable-unittest.cc

use crate::lib::string_view::string_view;
use crate::src::base::logging::{check, check_eq};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::heap::factory::Factory;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedHashTable, OrderedNameDictionary};
use crate::src::objects::property_details::{PropertyCellType, PropertyDetails};
use crate::src::objects::tagged::TaggedObject;
use crate::test_::unittests::objects::orderedhashtable_unittest;
use crate::test_::unittests::objects::orderedhashtable_unittest::{
    add, add_ordered_hash_set, add_ordered_name_dictionary, delete, delete_ordered_name_dictionary, verify,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn has_key(isolate: Ptr<Isolate>, table: Handle_2<OrderedNameDictionary>, key: TaggedObject) -> bool {
    table.find_entry(isolate, key).is_found()
}

pub unsafe fn test_empty_ordered_hash_table_ordered_hash_map(
    isolate: Ptr<Isolate>,
    factory: Ptr<Factory>,
    mut table: Handle_2<OrderedHashMap>,
) {
    check_eq!(0, table.number_of_elements(), c"0 == table->NumberOfElements()");
    let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
    let key1 = isolate.factory().internalize_utf8_string(string_view::of(c"key1"));
    let value1 = isolate.factory().internalize_utf8_string(string_view::of(c"value1"));
    table = add(isolate, table, key1, value1, details);
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(table));
    check_eq!(1, table.number_of_elements(), c"1 == table->NumberOfElements()");
    check!(
        orderedhashtable_unittest::has_key::<_, 2>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key1.deref().base.base)
        ),
        c"HasKey(isolate, table, *key1)"
    );
    let key2 = factory.internalize_utf8_string(string_view::of(c"key2"));
    let value2 = factory.internalize_utf8_string(string_view::of(c"value2"));
    check!(
        !orderedhashtable_unittest::has_key::<_, 2>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key2.deref().base.base)
        ),
        c"!HasKey(isolate, table, *key2)"
    );
    table = add(isolate, table, key2, value2, details);
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(table));
    check_eq!(2, table.number_of_elements(), c"2 == table->NumberOfElements()");
    check!(
        orderedhashtable_unittest::has_key::<_, 2>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key1.deref().base.base)
        ),
        c"HasKey(isolate, table, *key1)"
    );
    check!(
        orderedhashtable_unittest::has_key::<_, 2>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key2.deref().base.base)
        ),
        c"HasKey(isolate, table, *key2)"
    );
    let key3 = factory.internalize_utf8_string(string_view::of(c"key3"));
    let value3 = factory.internalize_utf8_string(string_view::of(c"value3"));
    check!(
        !orderedhashtable_unittest::has_key::<_, 2>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key3.deref().base.base)
        ),
        c"!HasKey(isolate, table, *key3)"
    );
    table = add(isolate, table, key3, value3, details);
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(table));
    check_eq!(3, table.number_of_elements(), c"3 == table->NumberOfElements()");
    check!(
        orderedhashtable_unittest::has_key::<_, 2>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key1.deref().base.base)
        ),
        c"HasKey(isolate, table, *key1)"
    );
    check!(
        orderedhashtable_unittest::has_key::<_, 2>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key2.deref().base.base)
        ),
        c"HasKey(isolate, table, *key2)"
    );
    check!(
        orderedhashtable_unittest::has_key::<_, 2>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key3.deref().base.base)
        ),
        c"HasKey(isolate, table, *key3)"
    );
    let key4 = factory.internalize_utf8_string(string_view::of(c"key4"));
    let value4 = factory.internalize_utf8_string(string_view::of(c"value4"));
    check!(
        !orderedhashtable_unittest::has_key::<_, 2>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key4.deref().base.base)
        ),
        c"!HasKey(isolate, table, *key4)"
    );
    table = delete::<
        _,
        2,
        { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
        { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
        { OrderedHashMap::PREFIX_SIZE },
    >(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base));
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(table));
    check_eq!(3, table.number_of_elements(), c"3 == table->NumberOfElements()");
    check_eq!(0, table.number_of_deleted_elements(), c"0 == table->NumberOfDeletedElements()");
    check!(
        !orderedhashtable_unittest::has_key::<_, 2>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key4.deref().base.base)
        ),
        c"!HasKey(isolate, table, *key4)"
    );
    table = add(isolate, table, key4, value4, details);
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(table));
    check_eq!(4, table.number_of_elements(), c"4 == table->NumberOfElements()");
    check_eq!(0, table.number_of_deleted_elements(), c"0 == table->NumberOfDeletedElements()");
    check!(
        orderedhashtable_unittest::has_key::<_, 2>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key4.deref().base.base)
        ),
        c"HasKey(isolate, table, *key4)"
    );
    check!(
        orderedhashtable_unittest::has_key::<_, 2>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key4.deref().base.base)
        ),
        c"HasKey(isolate, table, *key4)"
    );
    table = delete::<
        _,
        2,
        { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
        { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
        { OrderedHashMap::PREFIX_SIZE },
    >(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base));
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_map(table));
    check_eq!(3, table.number_of_elements(), c"3 == table->NumberOfElements()");
    check_eq!(1, table.number_of_deleted_elements(), c"1 == table->NumberOfDeletedElements()");
    check!(
        !orderedhashtable_unittest::has_key::<_, 2>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key4.deref().base.base)
        ),
        c"!HasKey(isolate, table, *key4)"
    );
}

pub unsafe fn test_empty_ordered_hash_table_ordered_hash_set(
    isolate: Ptr<Isolate>,
    factory: Ptr<Factory>,
    mut table: Handle_2<OrderedHashSet>,
) {
    check_eq!(0, table.number_of_elements(), c"0 == table->NumberOfElements()");
    let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
    let key1 = isolate.factory().internalize_utf8_string(string_view::of(c"key1"));
    let value1 = isolate.factory().internalize_utf8_string(string_view::of(c"value1"));
    table = add_ordered_hash_set(isolate, table, key1, value1, details);
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(table));
    check_eq!(1, table.number_of_elements(), c"1 == table->NumberOfElements()");
    check!(
        orderedhashtable_unittest::has_key::<_, 1>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key1.deref().base.base)
        ),
        c"HasKey(isolate, table, *key1)"
    );
    let key2 = factory.internalize_utf8_string(string_view::of(c"key2"));
    let value2 = factory.internalize_utf8_string(string_view::of(c"value2"));
    check!(
        !orderedhashtable_unittest::has_key::<_, 1>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key2.deref().base.base)
        ),
        c"!HasKey(isolate, table, *key2)"
    );
    table = add_ordered_hash_set(isolate, table, key2, value2, details);
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(table));
    check_eq!(2, table.number_of_elements(), c"2 == table->NumberOfElements()");
    check!(
        orderedhashtable_unittest::has_key::<_, 1>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key1.deref().base.base)
        ),
        c"HasKey(isolate, table, *key1)"
    );
    check!(
        orderedhashtable_unittest::has_key::<_, 1>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key2.deref().base.base)
        ),
        c"HasKey(isolate, table, *key2)"
    );
    let key3 = factory.internalize_utf8_string(string_view::of(c"key3"));
    let value3 = factory.internalize_utf8_string(string_view::of(c"value3"));
    check!(
        !orderedhashtable_unittest::has_key::<_, 1>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key3.deref().base.base)
        ),
        c"!HasKey(isolate, table, *key3)"
    );
    table = add_ordered_hash_set(isolate, table, key3, value3, details);
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(table));
    check_eq!(3, table.number_of_elements(), c"3 == table->NumberOfElements()");
    check!(
        orderedhashtable_unittest::has_key::<_, 1>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key1.deref().base.base)
        ),
        c"HasKey(isolate, table, *key1)"
    );
    check!(
        orderedhashtable_unittest::has_key::<_, 1>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key2.deref().base.base)
        ),
        c"HasKey(isolate, table, *key2)"
    );
    check!(
        orderedhashtable_unittest::has_key::<_, 1>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key3.deref().base.base)
        ),
        c"HasKey(isolate, table, *key3)"
    );
    let key4 = factory.internalize_utf8_string(string_view::of(c"key4"));
    let value4 = factory.internalize_utf8_string(string_view::of(c"value4"));
    check!(
        !orderedhashtable_unittest::has_key::<_, 1>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key4.deref().base.base)
        ),
        c"!HasKey(isolate, table, *key4)"
    );
    table = delete::<
        _,
        1,
        { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
        { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
        { OrderedHashSet::PREFIX_SIZE },
    >(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base));
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(table));
    check_eq!(3, table.number_of_elements(), c"3 == table->NumberOfElements()");
    check_eq!(0, table.number_of_deleted_elements(), c"0 == table->NumberOfDeletedElements()");
    check!(
        !orderedhashtable_unittest::has_key::<_, 1>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key4.deref().base.base)
        ),
        c"!HasKey(isolate, table, *key4)"
    );
    table = add_ordered_hash_set(isolate, table, key4, value4, details);
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(table));
    check_eq!(4, table.number_of_elements(), c"4 == table->NumberOfElements()");
    check_eq!(0, table.number_of_deleted_elements(), c"0 == table->NumberOfDeletedElements()");
    check!(
        orderedhashtable_unittest::has_key::<_, 1>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key4.deref().base.base)
        ),
        c"HasKey(isolate, table, *key4)"
    );
    check!(
        orderedhashtable_unittest::has_key::<_, 1>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key4.deref().base.base)
        ),
        c"HasKey(isolate, table, *key4)"
    );
    table = delete::<
        _,
        1,
        { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
        { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
        { OrderedHashSet::PREFIX_SIZE },
    >(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base));
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_hash_set(table));
    check_eq!(3, table.number_of_elements(), c"3 == table->NumberOfElements()");
    check_eq!(1, table.number_of_deleted_elements(), c"1 == table->NumberOfDeletedElements()");
    check!(
        !orderedhashtable_unittest::has_key::<_, 1>(
            isolate,
            table,
            TaggedObject::from_tagged_impl(key4.deref().base.base)
        ),
        c"!HasKey(isolate, table, *key4)"
    );
}

pub unsafe fn test_empty_ordered_hash_table_ordered_name_dictionary(
    isolate: Ptr<Isolate>,
    factory: Ptr<Factory>,
    mut table: Handle_2<OrderedNameDictionary>,
) {
    check_eq!(0, table.number_of_elements(), c"0 == table->NumberOfElements()");
    let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
    let key1 = isolate.factory().internalize_utf8_string(string_view::of(c"key1"));
    let value1 = isolate.factory().internalize_utf8_string(string_view::of(c"value1"));
    table = add_ordered_name_dictionary(isolate, table, key1, value1, details);
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(table));
    check_eq!(1, table.number_of_elements(), c"1 == table->NumberOfElements()");
    check!(
        has_key(isolate, table, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        c"HasKey(isolate, table, *key1)"
    );
    let key2 = factory.internalize_utf8_string(string_view::of(c"key2"));
    let value2 = factory.internalize_utf8_string(string_view::of(c"value2"));
    check!(
        !has_key(isolate, table, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        c"!HasKey(isolate, table, *key2)"
    );
    table = add_ordered_name_dictionary(isolate, table, key2, value2, details);
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(table));
    check_eq!(2, table.number_of_elements(), c"2 == table->NumberOfElements()");
    check!(
        has_key(isolate, table, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        c"HasKey(isolate, table, *key1)"
    );
    check!(
        has_key(isolate, table, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        c"HasKey(isolate, table, *key2)"
    );
    let key3 = factory.internalize_utf8_string(string_view::of(c"key3"));
    let value3 = factory.internalize_utf8_string(string_view::of(c"value3"));
    check!(
        !has_key(isolate, table, TaggedObject::from_tagged_impl(key3.deref().base.base)),
        c"!HasKey(isolate, table, *key3)"
    );
    table = add_ordered_name_dictionary(isolate, table, key3, value3, details);
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(table));
    check_eq!(3, table.number_of_elements(), c"3 == table->NumberOfElements()");
    check!(
        has_key(isolate, table, TaggedObject::from_tagged_impl(key1.deref().base.base)),
        c"HasKey(isolate, table, *key1)"
    );
    check!(
        has_key(isolate, table, TaggedObject::from_tagged_impl(key2.deref().base.base)),
        c"HasKey(isolate, table, *key2)"
    );
    check!(
        has_key(isolate, table, TaggedObject::from_tagged_impl(key3.deref().base.base)),
        c"HasKey(isolate, table, *key3)"
    );
    let key4 = factory.internalize_utf8_string(string_view::of(c"key4"));
    let value4 = factory.internalize_utf8_string(string_view::of(c"value4"));
    check!(
        !has_key(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"!HasKey(isolate, table, *key4)"
    );
    table = delete_ordered_name_dictionary(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base));
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(table));
    check_eq!(3, table.number_of_elements(), c"3 == table->NumberOfElements()");
    check_eq!(0, table.number_of_deleted_elements(), c"0 == table->NumberOfDeletedElements()");
    check!(
        !has_key(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"!HasKey(isolate, table, *key4)"
    );
    table = add_ordered_name_dictionary(isolate, table, key4, value4, details);
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(table));
    check_eq!(4, table.number_of_elements(), c"4 == table->NumberOfElements()");
    check_eq!(0, table.number_of_deleted_elements(), c"0 == table->NumberOfDeletedElements()");
    check!(
        has_key(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"HasKey(isolate, table, *key4)"
    );
    check!(
        has_key(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"HasKey(isolate, table, *key4)"
    );
    table = delete_ordered_name_dictionary(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base));
    verify(isolate, <DirectHandle<HeapObject>>::from_handle_ordered_name_dictionary(table));
    check_eq!(3, table.number_of_elements(), c"3 == table->NumberOfElements()");
    check_eq!(1, table.number_of_deleted_elements(), c"1 == table->NumberOfDeletedElements()");
    check!(
        !has_key(isolate, table, TaggedObject::from_tagged_impl(key4.deref().base.base)),
        c"!HasKey(isolate, table, *key4)"
    );
}
