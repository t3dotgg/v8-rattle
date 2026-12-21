// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/json/json-parser.cc, src/json/json-parser.h
// What libv8.so has in another form than src/json/json_parser.rs, or alone.

use super::*;

impl JsonParser<u8> {
    pub unsafe extern "C" fn update_pointers_callback_c(p0: *mut rt::c_void) {
        Self::update_pointers_callback(Ptr::new(p0))
    }

    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        source: Handle_2<String>,
        script_details: OptionalScriptDetails,
    ) {
        self.m().isolate = isolate;
        self.m().object_constructor = self.isolate.object_function();
        self.m().original_source = source;
        self.m().source = Handle_2::<String>::new();
        self.m().script_details = script_details;
        self.m().parsed_val_node = MaybeHandle::<Object>::new();
        self.element_stack.construct();
        self.property_stack.construct();
        self.double_elements.construct();
        self.smi_elements.construct();
        self.m().remaining_heuristic_internalizations =
            V8_FLAGS.json_parse_max_heuristically_internalized_strings.to_value();
        let mut start: usize = 0;
        let length = source.length() as usize;
        if is_sliced_string_heap_object(source.deref().base) {
            let string = cast::<SlicedString, String, _, Tagged<SlicedString>>(source.deref());
            start = (*string.arrow()).offset() as usize;
            let parent = string.parent();
            if is_thin_string_heap_object(parent.base) {
                parent.assign::<InternalizedString, _>(
                    cast::<ThinString, String, _, Tagged<ThinString>>(parent).actual(),
                );
            }
            self.m().source = handle::<_, Handle_2<String>>(parent, isolate);
        } else {
            self.m().source = String::flatten_isolate_string_handle(isolate, source, AllocationType::Young);
        }
        // JsonParser with --shared-string-table is currently not supported on worker
        // threads due to known issues (see crbug.com/486551890).
        // We still allow fuzzers to explore this path further.
        if StringShape::new(self.source.deref()).is_external() {
            self.m().chars =
                cast::<ExternalOneByteString, String, _, Tagged<ExternalOneByteString>>(self.source.deref())
                    .get_chars();
            self.m().chars_may_relocate = false;
        } else {
            let no_gc = DisallowGarbageCollection::new();
            isolate.main_thread_local_heap().add_gc_epilogue_callback(
                Some(Self::update_pointers_callback_c),
                self.p().cast(),
                GCCallbacksInSafepoint::ALL,
            );
            self.m().chars =
                cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(self.source.deref()).get_chars(no_gc);
            self.m().chars_may_relocate = true;
        }
        self.m().cursor = self.chars.add(start);
        self.m().end = self.cursor.add(length);
    }

    pub unsafe fn destroy(&self) {
        if self.chars_may_relocate {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
            self.isolate()
                .main_thread_local_heap()
                .remove_gc_epilogue_callback(Some(Self::update_pointers_callback_c), self.p().cast());
        } else {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
        }
        self.smi_elements.destroy();
        self.double_elements.destroy();
        self.property_stack.destroy();
        self.element_stack.destroy();
    }
}

impl JsonParser<u16> {
    pub unsafe extern "C" fn update_pointers_callback_c(p0: *mut rt::c_void) {
        Self::update_pointers_callback(Ptr::new(p0))
    }

    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        source: Handle_2<String>,
        script_details: OptionalScriptDetails,
    ) {
        self.m().isolate = isolate;
        self.m().object_constructor = self.isolate.object_function();
        self.m().original_source = source;
        self.m().source = Handle_2::<String>::new();
        self.m().script_details = script_details;
        self.m().parsed_val_node = MaybeHandle::<Object>::new();
        self.element_stack.construct();
        self.property_stack.construct();
        self.double_elements.construct();
        self.smi_elements.construct();
        self.m().remaining_heuristic_internalizations =
            V8_FLAGS.json_parse_max_heuristically_internalized_strings.to_value();
        let mut start: usize = 0;
        let length = source.length() as usize;
        if is_sliced_string_heap_object(source.deref().base) {
            let string = cast::<SlicedString, String, _, Tagged<SlicedString>>(source.deref());
            start = (*string.arrow()).offset() as usize;
            let parent = string.parent();
            if is_thin_string_heap_object(parent.base) {
                parent.assign::<InternalizedString, _>(
                    cast::<ThinString, String, _, Tagged<ThinString>>(parent).actual(),
                );
            }
            self.m().source = handle::<_, Handle_2<String>>(parent, isolate);
        } else {
            self.m().source = String::flatten_isolate_string_handle(isolate, source, AllocationType::Young);
        }
        // JsonParser with --shared-string-table is currently not supported on worker
        // threads due to known issues (see crbug.com/486551890).
        // We still allow fuzzers to explore this path further.
        if StringShape::new(self.source.deref()).is_external() {
            self.m().chars =
                cast::<ExternalTwoByteString, String, _, Tagged<ExternalTwoByteString>>(self.source.deref())
                    .get_chars();
            self.m().chars_may_relocate = false;
        } else {
            let no_gc = DisallowGarbageCollection::new();
            isolate.main_thread_local_heap().add_gc_epilogue_callback(
                Some(Self::update_pointers_callback_c),
                self.p().cast(),
                GCCallbacksInSafepoint::ALL,
            );
            self.m().chars =
                cast::<SeqTwoByteString, String, _, Tagged<SeqTwoByteString>>(self.source.deref()).get_chars(no_gc);
            self.m().chars_may_relocate = true;
        }
        self.m().cursor = self.chars.add(start);
        self.m().end = self.cursor.add(length);
    }

    pub unsafe fn destroy(&self) {
        if self.chars_may_relocate {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
            self.isolate()
                .main_thread_local_heap()
                .remove_gc_epilogue_callback(Some(Self::update_pointers_callback_c), self.p().cast());
        } else {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
        }
        self.smi_elements.destroy();
        self.double_elements.destroy();
        self.property_stack.destroy();
        self.element_stack.destroy();
    }
}
