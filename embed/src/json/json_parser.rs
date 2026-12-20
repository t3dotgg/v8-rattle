// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/json/json-parser.cc, src/json/json-parser.h
// What libv8.so has in another form than src/json/json_parser.rs, or alone.

use super::*;

impl<Char: Copy> JsonParser<Char> {
    #[inline]
    pub unsafe fn update_pointers_callback<T: Copy>(parser: *mut rt::c_void)
    where
        T: GetChars<Char>,
    {
        Self::update_pointers::<T>(parser as *mut Self);
    }
}

impl JsonParser<u8> {
    pub unsafe extern "C" fn update_pointers_callback_c(p0: *mut rt::c_void) {
        Self::update_pointers_callback::<SeqOneByteString>(p0)
    }

    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        source: Handle<String>,
        script_details: OptionalScriptDetails,
    ) {
        (*this).isolate = isolate;
        (*this).object_constructor = Isolate::object_function((*this).isolate);
        (*this).original_source = source;
        (*this).source = Handle::<String>::new();
        (*this).script_details = script_details;
        (*this).parsed_val_node = MaybeHandle::<Object>::new();
        <SmallVector<Handle<Object>, 128>>::construct::<{ INLINE_SIZE_128 }>(&raw mut (*this).element_stack);
        <SmallVector<JsonProperty, 32>>::construct::<{ INLINE_SIZE_32 }>(&raw mut (*this).property_stack);
        <SmallVector<f64, 64>>::construct::<{ INLINE_SIZE_64 }>(&raw mut (*this).double_elements);
        <SmallVector<i32, 64>>::construct::<{ INLINE_SIZE_64 }>(&raw mut (*this).smi_elements);
        (*this).remaining_heuristic_internalizations =
            V8_FLAGS.json_parse_max_heuristically_internalized_strings.to_u32();
        let mut start: usize = 0;
        let length = String::length(source.arrow().arrow()) as usize;
        if is_sliced_string_heap_object(source.deref().base) {
            let string = cast::<Tagged<String>, Tagged<SlicedString>, SlicedString, String>(source.deref());
            start = SlicedString::offset(string.arrow()) as usize;
            let mut parent = SlicedString::parent(string.arrow());
            if is_thin_string_heap_object(parent.base) {
                <Tagged<String>>::assign::<Tagged<InternalizedString>, InternalizedString>(
                    &raw mut parent,
                    ThinString::actual(cast::<Tagged<String>, Tagged<ThinString>, ThinString, String>(parent).arrow()),
                );
            }
            (*this).source = handle::<Tagged<String>, String>(parent, isolate);
        } else {
            (*this).source = String::flatten_isolate_string_handle(isolate, source, AllocationType::Young);
        }
        // JsonParser with --shared-string-table is currently not supported on worker
        // threads due to known issues (see crbug.com/486551890).
        // We still allow fuzzers to explore this path further.
        if StringShape::new((*this).source.deref()).is_external() {
            (*this).chars = ExternalOneByteString::get_chars(
                cast::<Tagged<String>, Tagged<ExternalOneByteString>, ExternalOneByteString, String>(
                    (*this).source.deref(),
                )
                .arrow(),
            );
            (*this).chars_may_relocate = false;
        } else {
            let no_gc = DisallowGarbageCollection::new();
            LocalHeap::add_gc_epilogue_callback(
                Isolate::main_thread_local_heap(isolate),
                Some(Self::update_pointers_callback_c),
                this as *mut rt::c_void,
                GCCallbacksInSafepoint::ALL,
            );
            (*this).chars = SeqOneByteString::get_chars(
                cast::<Tagged<String>, Tagged<SeqOneByteString>, SeqOneByteString, String>((*this).source.deref())
                    .arrow(),
                no_gc,
            );
            (*this).chars_may_relocate = true;
        }
        (*this).cursor = (*this).chars.add(start);
        (*this).end = (*this).cursor.add(length);
    }

    pub unsafe fn destroy(this: *mut Self) {
        if (*this).chars_may_relocate {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
            LocalHeap::remove_gc_epilogue_callback(
                Isolate::main_thread_local_heap(Self::isolate(this)),
                Some(Self::update_pointers_callback_c),
                this as *mut rt::c_void,
            );
        } else {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
        }
        <SmallVector<i32, 64>>::destroy(&raw mut (*this).smi_elements);
        <SmallVector<f64, 64>>::destroy(&raw mut (*this).double_elements);
        <SmallVector<JsonProperty, 32>>::destroy(&raw mut (*this).property_stack);
        <SmallVector<Handle<Object>, 128>>::destroy(&raw mut (*this).element_stack);
    }
}

impl JsonParser<u16> {
    pub unsafe extern "C" fn update_pointers_callback_c(p0: *mut rt::c_void) {
        Self::update_pointers_callback::<SeqTwoByteString>(p0)
    }

    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        source: Handle<String>,
        script_details: OptionalScriptDetails,
    ) {
        (*this).isolate = isolate;
        (*this).object_constructor = Isolate::object_function((*this).isolate);
        (*this).original_source = source;
        (*this).source = Handle::<String>::new();
        (*this).script_details = script_details;
        (*this).parsed_val_node = MaybeHandle::<Object>::new();
        <SmallVector<Handle<Object>, 128>>::construct::<{ INLINE_SIZE_128 }>(&raw mut (*this).element_stack);
        <SmallVector<JsonProperty, 32>>::construct::<{ INLINE_SIZE_32 }>(&raw mut (*this).property_stack);
        <SmallVector<f64, 64>>::construct::<{ INLINE_SIZE_64 }>(&raw mut (*this).double_elements);
        <SmallVector<i32, 64>>::construct::<{ INLINE_SIZE_64 }>(&raw mut (*this).smi_elements);
        (*this).remaining_heuristic_internalizations =
            V8_FLAGS.json_parse_max_heuristically_internalized_strings.to_u32();
        let mut start: usize = 0;
        let length = String::length(source.arrow().arrow()) as usize;
        if is_sliced_string_heap_object(source.deref().base) {
            let string = cast::<Tagged<String>, Tagged<SlicedString>, SlicedString, String>(source.deref());
            start = SlicedString::offset(string.arrow()) as usize;
            let mut parent = SlicedString::parent(string.arrow());
            if is_thin_string_heap_object(parent.base) {
                <Tagged<String>>::assign::<Tagged<InternalizedString>, InternalizedString>(
                    &raw mut parent,
                    ThinString::actual(cast::<Tagged<String>, Tagged<ThinString>, ThinString, String>(parent).arrow()),
                );
            }
            (*this).source = handle::<Tagged<String>, String>(parent, isolate);
        } else {
            (*this).source = String::flatten_isolate_string_handle(isolate, source, AllocationType::Young);
        }
        // JsonParser with --shared-string-table is currently not supported on worker
        // threads due to known issues (see crbug.com/486551890).
        // We still allow fuzzers to explore this path further.
        if StringShape::new((*this).source.deref()).is_external() {
            (*this).chars = ExternalTwoByteString::get_chars(
                cast::<Tagged<String>, Tagged<ExternalTwoByteString>, ExternalTwoByteString, String>(
                    (*this).source.deref(),
                )
                .arrow(),
            );
            (*this).chars_may_relocate = false;
        } else {
            let no_gc = DisallowGarbageCollection::new();
            LocalHeap::add_gc_epilogue_callback(
                Isolate::main_thread_local_heap(isolate),
                Some(Self::update_pointers_callback_c),
                this as *mut rt::c_void,
                GCCallbacksInSafepoint::ALL,
            );
            (*this).chars = SeqTwoByteString::get_chars(
                cast::<Tagged<String>, Tagged<SeqTwoByteString>, SeqTwoByteString, String>((*this).source.deref())
                    .arrow(),
                no_gc,
            );
            (*this).chars_may_relocate = true;
        }
        (*this).cursor = (*this).chars.add(start);
        (*this).end = (*this).cursor.add(length);
    }

    pub unsafe fn destroy(this: *mut Self) {
        if (*this).chars_may_relocate {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
            LocalHeap::remove_gc_epilogue_callback(
                Isolate::main_thread_local_heap(Self::isolate(this)),
                Some(Self::update_pointers_callback_c),
                this as *mut rt::c_void,
            );
        } else {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
        }
        <SmallVector<i32, 64>>::destroy(&raw mut (*this).smi_elements);
        <SmallVector<f64, 64>>::destroy(&raw mut (*this).double_elements);
        <SmallVector<JsonProperty, 32>>::destroy(&raw mut (*this).property_stack);
        <SmallVector<Handle<Object>, 128>>::destroy(&raw mut (*this).element_stack);
    }
}
