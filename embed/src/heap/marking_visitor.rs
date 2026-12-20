// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-visitor-inl.h, src/heap/marking-visitor.h
// What libv8.so has in another form than src/heap/marking_visitor.rs, or alone.

use super::*;

impl<ConcreteVisitor: Copy> MarkingVisitorBase<ConcreteVisitor> {
    #[inline(always)]
    pub unsafe fn visit_ephemeron_hash_table(
        this: *mut Self,
        map: Tagged<Map>,
        table: Tagged<EphemeronHashTable>,
        p3: MaybeObjectSize,
    ) -> usize
    where
        ConcreteVisitor: RecordSlot<CompressedObjectSlot, { RecordYoungSlot::Yes as u8 }, true>
            + RecordSlot<CompressedHeapObjectSlot, { RecordYoungSlot::No as u8 }, false>
            + RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>,
    {
        WorklistLocal::<Tagged<EphemeronHashTable>, 64>::push(
            &raw mut (*(*this).local_weak_objects).ephemeron_hash_tables_local,
            table,
        );
        let use_key_to_values = !(*this).key_to_values.is_null();
        let mut range = HashTableBase::iterate_entries(table.arrow() as *const HashTableBase);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let key_slot =
                    <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                        table.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
                            { ENTRY_SIZE },
                            { ELEMENTS_START_INDEX },
                        >(i) as u32,
                    );
                let key = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(HashTable::<
                    EphemeronHashTable,
                    EphemeronHashTableShape,
                >::key_at_with_tag(
                    table.arrow() as *mut HashTable<EphemeronHashTable, EphemeronHashTableShape>,
                    i,
                    RELAXED_LOAD,
                ));
                <ConcreteVisitor as RecordSlot<CompressedObjectSlot, { RecordYoungSlot::Yes as u8 }, true>>::record_slot(HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>), table.base, key_slot, key);
                let value_slot =
                    <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                        table.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_value_index(i)
                            as u32,
                    );
                // Objects in the shared heap are prohibited from being used as keys in
                // WeakMaps and WeakSets and therefore cannot be ephemeron keys. See also
                // MarkCompactCollector::process_ephemeron.
                if MarkingHelper::is_marked_or_always_live_marking_state(
                    (*this).heap,
                    FullMarkingVisitorBase::<ConcreteVisitor>::marking_state(
                        HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>)
                            as *const FullMarkingVisitorBase<ConcreteVisitor>,
                    ),
                    key,
                ) {
                    Self::visit_pointer(this, table.base, value_slot);
                } else {
                    let value_obj = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::value_at(
                        table.arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                        i,
                    );
                    if is_heap_object(value_obj) {
                        let value = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(value_obj);
                        <ConcreteVisitor as RecordSlot<CompressedObjectSlot, { RecordYoungSlot::No as u8 }, false>>::record_slot(HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>), table.base, value_slot, value);
                        let target_worklist = MarkingHelper::should_mark_object((*this).heap, value);
                        if !target_worklist.to_bool() {
                            break 'next;
                        }
                        // Revisit ephemerons with both key and value unreachable at end
                        // of concurrent marking cycle.
                        if (*FullMarkingVisitorBase::<ConcreteVisitor>::marking_state(
                            HeapVisitor::<ConcreteVisitor>::concrete_visitor(this as *mut HeapVisitor<ConcreteVisitor>)
                                as *const FullMarkingVisitorBase<ConcreteVisitor>,
                        ))
                        .base
                        .is_unmarked(value)
                        {
                            if !use_key_to_values {
                                WorklistLocal::<Ephemeron, 64>::push(
                                    &raw mut (*(*this).local_weak_objects).next_ephemerons_local,
                                    Ephemeron { key, value },
                                );
                            } else {
                                let it = raw_hash_map::<RawHashSetHeapObject>::try_emplace_2::<
                                    TaggedHeapObject,
                                    RawHashSetIteratorHeapObject,
                                    SmallVector<TaggedHeapObject, 1>,
                                    pair<TaggedHeapObject, SmallVector<TaggedHeapObject, 1>>,
                                    FlatHashMapPolicyBase,
                                    FlatHashMapPolicyBase,
                                >(
                                    (*this).key_to_values as *mut raw_hash_map<RawHashSetHeapObject>,
                                    &raw const key,
                                )
                                .first;
                                <SmallVector<TaggedHeapObject, 1>>::push_back(
                                    &raw mut (*RawHashSetIteratorHeapObject::arrow(&raw const it)).second,
                                    value,
                                );
                            }
                        }
                    }
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        *SafeHeapObjectSize::value_move(&mut HeapObject::safe_size_from_map(table.arrow() as *const HeapObject, map))
            as usize
    }
}
