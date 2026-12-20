// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-base-inl.h, src/heap/factory-base.cc, src/heap/factory-base.h
// What libv8.so has in another form than src/heap/factory_base.rs, or alone.

use super::*;

impl<Impl: Copy> FactoryBase<Impl> {
    pub unsafe fn allocate_raw_one_byte_internalized_string<T: Copy>(
        this: *mut Self,
        length: i32,
        raw_hash_field: u32,
    ) -> handles::Handle<SeqOneByteString>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        Impl: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
        Tagged<SeqOneByteString>: modules::Handle<T, SeqOneByteString>,
    {
        let _cmp = cmp_ge_impl_u32_2::<u32>(String::MAX_LENGTH, length);
        rt::check!(_cmp, v8_fatal, c"String::kMaxLength >= length");
        // The canonical empty_string is the only zero-length string we allow.
        let map = <Tagged<Map>>::from_tagged_read_only(
            <Self as ReadOnlyRoots>::read_only_roots(this).internalized_one_byte_string_map(),
        );
        let size = SeqOneByteString::size_for(length);
        // TODO(jgruber): Can we promote these in ReadOnlyPromotion instead? There
        // must've been a reason we didn't do so initially, but it may no longer
        // apply.
        let can_alloc_in_ro_space =
            <Impl as CanAllocateInReadOnlySpace>::can_allocate_in_read_only_space(Self::impl_(this))
                && size <= MAX_REGULAR_HEAP_OBJECT_SIZE;
        let allocation = Self::refine_allocation_type_for_in_place_internalizable_string(
            this,
            if can_alloc_in_ro_space { AllocationType::ReadOnly } else { AllocationType::Old },
            map,
        );
        let result = <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
            this,
            size,
            allocation,
            map,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        let answer = cast::<TaggedHeapObject, Tagged<SeqOneByteString>, SeqOneByteString, HeapObject>(result);
        SeqOneByteString::clear_padding_destructively(answer.arrow(), length as u32);
        String::set_length(answer.arrow() as *mut String, length as u32);
        Name::set_raw_hash_field(answer.arrow() as *mut Name, raw_hash_field);
        <Tagged<SeqOneByteString> as modules::Handle<T, SeqOneByteString>>::handle(
            answer,
            <Self as Isolate<T>>::isolate(this),
        )
    }

    pub unsafe fn allocate_raw_two_byte_internalized_string<T: Copy>(
        this: *mut Self,
        length: i32,
        raw_hash_field: u32,
    ) -> handles::Handle<SeqTwoByteString>
    where
        Self: ReadOnlyRoots + AllocateRawWithImmortalMap + Isolate<T>,
        Impl: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
        Tagged<SeqTwoByteString>: modules::Handle<T, SeqTwoByteString>,
    {
        let _cmp = cmp_ge_impl_u32_2::<u32>(String::MAX_LENGTH, length);
        rt::check!(_cmp, v8_fatal, c"String::kMaxLength >= length");
        let map = <Tagged<Map>>::from_tagged_read_only(
            <Self as ReadOnlyRoots>::read_only_roots(this).internalized_two_byte_string_map(),
        );
        let size = SeqTwoByteString::size_for(length);
        // TODO(jgruber): Can we promote these in ReadOnlyPromotion instead? There
        // must've been a reason we didn't do so initially, but it may no longer
        // apply.
        let can_alloc_in_ro_space =
            <Impl as CanAllocateInReadOnlySpace>::can_allocate_in_read_only_space(Self::impl_(this))
                && size <= MAX_REGULAR_HEAP_OBJECT_SIZE;
        let answer = cast::<TaggedHeapObject, Tagged<SeqTwoByteString>, SeqTwoByteString, HeapObject>(
            <Self as AllocateRawWithImmortalMap>::allocate_raw_with_immortal_map(
                this,
                size,
                Self::refine_allocation_type_for_in_place_internalizable_string(
                    this,
                    if can_alloc_in_ro_space { AllocationType::ReadOnly } else { AllocationType::Old },
                    map,
                ),
                map,
                AllocationAlignment::TaggedAligned,
                AllocationHint::new(),
            ),
        );
        SeqTwoByteString::clear_padding_destructively(answer.arrow(), length as u32);
        String::set_length(answer.arrow() as *mut String, length as u32);
        Name::set_raw_hash_field(answer.arrow() as *mut Name, raw_hash_field);
        <Tagged<SeqTwoByteString> as modules::Handle<T, SeqTwoByteString>>::handle(
            answer,
            <Self as Isolate<T>>::isolate(this),
        )
    }
}
