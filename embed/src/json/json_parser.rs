// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/json/json-parser.cc, src/json/json-parser.h
// What libv8.so has in another form than src/json/json_parser.rs, or alone.

use super::*;
use crate::lib::tuple::{TupleObjectHandleHandle, TupleObjectHandleMaybeHandle};
use crate::src::base::logging::unreachable;

impl<Char: Copy> JsonParser<Char> {
    pub unsafe fn parse_json_value_should_track_json_source<
        const N: u8,
        const M: u16,
        const K: u8,
        const L: u16,
        const N2: u8,
        const N2_2: u16,
        const N2_3: u8,
        const N2_4: u16,
        const N2_5: u8,
        const N2_6: u16,
    >(
        this: *mut Self,
    ) -> MaybeHandle<Object>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Char: Invoke<Char, *const Char> + GetTokenForCharacter,
        Self: MakeString
            + ScanJsonString
            + ParseJsonNumberAsDoubleOrSmi
            + IsNextToken<Char, { JsonToken::RBRACE as u8 }, N, M>
            + SkipWhitespace<Char>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + ScanJsonPropertyKey<Char>
            + IsNextToken<Char, { JsonToken::COLON as u8 }, K, L>
            + IsNextToken<Char, { JsonToken::RBRACK as u8 }, N2, N2_2>
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + CurrentCharacter
            + IsNextToken<Char, { JsonToken::COMMA as u8 }, N2_3, N2_4>
            + IsNextToken<Char, { JsonToken::STRING as u8 }, N2_5, N2_6>,
        *const Char: CompareCharsEqualUnsigned<u8>,
        JsonContinuation<Char>: Type,
        *const u8: CompareCharsEqual<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        rt::object!(cont = JsonContinuations::<Char>::construct((*this).isolate));
        let mut value = Handle::<Object>::new();
        // When should_track_json_source is true, we use val_node to record current
        // JSON value's parse node.
        //
        // For primitive values, the val_node is the source string of the JSON value.
        //
        // For JSObject values, the val_node is an ObjectHashTable in which the key is
        // the property name and the first value is the property value's parse
        // node. The order in which properties are defined may be different from the
        // order in which properties are enumerated when calling
        // InternalizeJSONProperty for the JSObject value. E.g., the JSON source
        // string is '{"a": 1, "1": 2}', and the properties enumerate order is ["1",
        // "a"]. Moreover, properties may be defined repeatedly in the JSON string.
        // E.g., the JSON string is '{"a": 1, "a": 1}', and the properties enumerate
        // order is ["a"]. So we cannot use the FixedArray to record the properties's
        // parse node by the order in which properties are defined and we use a
        // ObjectHashTable here to record the property name and the property's parse
        // node. We then look up the property's parse node by the property name when
        // calling InternalizeJSONProperty. The second value associated with the key
        // is the property value's snapshot.
        //
        // For JSArray values, the val_node is a FixedArray containing the parse nodes
        // and snapshots of the elements.
        //
        // For information about snapshotting, see below.
        let mut val_node = Handle::<Object>::new();
        // Record the start position and end position for the primitive values.
        let mut start_position: u32 = 0;
        // Workaround for -Wunused-but-set-variable on old gcc versions (version < 8).
        // element_val_node_stack is used to track all the elements's
        // parse nodes. And we use this to construct the JSArray's
        // parse node and value snapshot.
        rt::object!(
            SmallVector<Handle<Object>, 16>,
            element_val_node_stack = <SmallVector<Handle<Object>, 16>>::construct::<{ INLINE_SIZE_16 }>()
        );
        // property_val_node_stack is used to track all the property
        // value's parse nodes. And we use this to construct the
        // JSObject's parse node and value snapshot.
        rt::object!(
            SmallVector<Handle<Object>, 16>,
            property_val_node_stack = <SmallVector<Handle<Object>, 16>>::construct::<{ INLINE_SIZE_16 }>()
        );
        loop {
            // Produce a json value.
            //
            // Iterate until a value is produced. Starting but not immediately finishing
            // objects and arrays will cause the loop to continue until a first member
            // is completed.
            'outer: loop {
                Self::get_next_non_whitespace_token(this);
                // The switch is immediately followed by 'break' so we can use 'break' to
                // break out of the loop, and 'continue' to continue the loop.

                start_position = Self::position(this);
                match Self::peek(this) {
                    JsonToken::STRING => {
                        Self::consume(this, JsonToken::STRING);
                        value = Handle::<Object>::from_handle(<Self as MakeString>::make_string(
                            this,
                            &<Self as ScanJsonString>::scan_json_string(this, false),
                            Handle::<String>::new(),
                        ));
                        let end_position = Self::position(this);
                        val_node = Handle::<Object>::from_handle(Factory::new_sub_string_handle(
                            Isolate::factory((*this).isolate),
                            (*this).source,
                            start_position,
                            end_position,
                        ));
                    }
                    JsonToken::NUMBER => {
                        value = Self::parse_json_number(this);
                        let end_position = Self::position(this);
                        val_node = Handle::<Object>::from_handle(Factory::new_sub_string_handle(
                            Isolate::factory((*this).isolate),
                            (*this).source,
                            start_position,
                            end_position,
                        ));
                    }
                    JsonToken::LBRACE => 'switch: {
                        Self::consume(this, JsonToken::LBRACE);
                        if Self::check::<{ JsonToken::RBRACE as u8 }, N, M>(this) {
                            // TODO(verwaest): Directly use the map instead.
                            value = Handle::<Object>::from_handle(Factory::new_js_object(
                                Self::factory(this),
                                DirectHandle::from_handle((*this).object_constructor),
                                AllocationType::Young,
                                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                            ));
                            val_node = Handle::<Object>::from_handle(HashTable::<
                                ObjectTwoHashTable,
                                ObjectMultiHashTableShape,
                            >::make(
                                (*this).isolate,
                                0,
                                AllocationType::Young,
                                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                            ));
                            break 'switch;
                        }
                        // Start parsing an object with properties.
                        JsonContinuations::make(
                            cont,
                            JsonContinuationType::ObjectProperty,
                            SmallVector::size(&raw const (*this).property_stack),
                        );
                        // Parse the property key.
                        // get_next_non_whitespace_token was already performed by
                        // Check(JsonToken::RBRACE).
                        if !Self::expect::<{ JsonToken::STRING as u8 }>(
                            this,
                            optional::from_value(MessageTemplate::JsonParseExpectedPropNameOrRBrace),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        SmallVector::emplace_back_4::<JsonString, _>(
                            &raw mut (*this).property_stack,
                            &mut <Self as ScanJsonPropertyKey<Char>>::scan_json_property_key(
                                this,
                                JsonContinuations::current_mut(cont),
                            ),
                        );
                        SmallVector::emplace_back(property_val_node_stack, &mut Handle::<Object>::new());
                        if !Self::expect_next::<{ JsonToken::COLON as u8 }, K, L>(
                            this,
                            optional::from_value(MessageTemplate::JsonParseExpectedColonAfterPropertyName),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Continue to start producing the first property value.
                        continue 'outer;
                    }
                    JsonToken::LBRACK => 'switch: {
                        Self::consume(this, JsonToken::LBRACK);
                        if Self::check::<{ JsonToken::RBRACK as u8 }, N2, N2_2>(this) {
                            value = Handle::<Object>::from_handle(Factory::new_js_array(
                                Self::factory(this),
                                0,
                                ElementsKind::PACKED_SMI_ELEMENTS,
                                AllocationType::Young,
                            ));
                            val_node = Handle::<Object>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                                Self::factory(this) as *mut FactoryBase<Factory>,
                                0,
                                AllocationType::Young,
                                AllocationHint::new(),
                            ));
                            break 'switch;
                        }
                        // Start parsing an array with elements.
                        JsonContinuations::make(
                            cont,
                            JsonContinuationType::ArrayElement,
                            SmallVector::size(&raw const (*this).element_stack),
                        );
                        // Continue to start producing the first array element.
                        continue 'outer;
                    }
                    JsonToken::TRUE_LITERAL => {
                        Self::scan_literal::<5>(this, rt::literal(b"true\0"));
                        value = Handle::<Object>::from_handle(FactoryBase::<Factory>::true_value(
                            Self::factory(this) as *mut FactoryBase<Factory>
                        ));
                        val_node = Handle::<Object>::from_handle(FactoryBase::true_string::<Isolate>(
                            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                        ));
                    }
                    JsonToken::FALSE_LITERAL => {
                        Self::scan_literal::<6>(this, rt::literal(b"false\0"));
                        value = Handle::<Object>::from_handle(FactoryBase::<Factory>::false_value(
                            Self::factory(this) as *mut FactoryBase<Factory>
                        ));
                        val_node = Handle::<Object>::from_handle(FactoryBase::false_string::<Isolate>(
                            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                        ));
                    }
                    JsonToken::NULL_LITERAL => {
                        Self::scan_literal::<5>(this, rt::literal(b"null\0"));
                        value = Handle::<Object>::from_handle(FactoryBase::<Factory>::null_value(
                            Self::factory(this) as *mut FactoryBase<Factory>
                        ));
                        val_node = Handle::<Object>::from_handle(FactoryBase::null_string::<Isolate>(
                            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                        ));
                    }
                    JsonToken::COLON
                    | JsonToken::COMMA
                    | JsonToken::ILLEGAL
                    | JsonToken::RBRACE
                    | JsonToken::RBRACK
                    | JsonToken::EOS => {
                        Self::report_unexpected_character(this, <Self as CurrentCharacter>::current_character(this));
                        return MaybeHandle::new();
                    }
                    JsonToken::WHITESPACE => {
                        unreachable!();
                    }
                }
                // Done producing a value, consume it.
                break;
            }
            // Consume a produced json value.
            //
            // Iterate as long as values are produced (arrays or object literals are
            // finished).
            'outer: loop {
                // The switch is immediately followed by 'break' so we can use 'break' to
                // break out of the loop, and 'continue' to continue the loop.
                match <JsonContinuation<Char> as Type>::type_(JsonContinuations::current_mut(cont)) {
                    JsonContinuationType::Return => {
                        let mut t = JsonContinuations::close_and_escape_with_val_node(cont, value, val_node);
                        TupleObjectHandleMaybeHandle::assign_pair(
                            &mut tie_with_2_args::<_, _, TupleObjectHandleMaybeHandle>(
                                &raw mut value,
                                &raw mut (*this).parsed_val_node,
                            ),
                            &raw mut t,
                        );
                        return MaybeHandle::from_handle(value);
                    }
                    JsonContinuationType::ObjectProperty => 'switch: {
                        // Store the previous property value into its property info.
                        (*SmallVector::back_mut(&raw mut (*this).property_stack)).value = value;
                        *SmallVector::back_mut(property_val_node_stack) = val_node;
                        if Self::check::<{ JsonToken::COMMA as u8 }, N2_3, N2_4>(this) {
                            // Parse the property key.
                            if !Self::expect_next::<{ JsonToken::STRING as u8 }, N2_5, N2_6>(
                                this,
                                optional::from_value(MessageTemplate::JsonParseExpectedDoubleQuotedPropertyName),
                            ) {
                                return MaybeHandle::<Object>::new();
                            }
                            SmallVector::emplace_back_4::<JsonString, _>(
                                &raw mut (*this).property_stack,
                                &mut <Self as ScanJsonPropertyKey<Char>>::scan_json_property_key(
                                    this,
                                    JsonContinuations::current_mut(cont),
                                ),
                            );
                            SmallVector::emplace_back(property_val_node_stack, &mut Handle::<Object>::new());
                            if !Self::expect_next::<{ JsonToken::COLON as u8 }, K, L>(
                                this,
                                optional::from_value(MessageTemplate::JsonParseExpectedColonAfterPropertyName),
                            ) {
                                return MaybeHandle::<Object>::new();
                            }
                            // Break to start producing the subsequent property value.
                            break 'switch;
                        }
                        let mut feedback = Handle::<Map>::new();
                        if JsonContinuations::<Char>::has_array_feedback(
                            cont,
                            SmallVector::size(&raw const (*this).element_stack),
                        ) && is_js_object((*SmallVector::back_mut(&raw mut (*this).element_stack)).deref_object())
                        {
                            let maybe_feedback = HeapObject::map(
                                cast::<JSObject, Object, _, Tagged<JSObject>>(
                                    (*SmallVector::back_mut(&raw mut (*this).element_stack)).deref_object(),
                                )
                                .arrow() as *const HeapObject,
                            );
                            // Don't consume feedback from objects with a map that's detached
                            // from the transition tree.
                            if !Map::is_detached(maybe_feedback.arrow(), (*this).isolate) {
                                feedback = handle::<Map, Tagged<Map>>(maybe_feedback, (*this).isolate);
                            }
                        }
                        value = Handle::<Object>::from_handle(Self::build_json_object_should_track_json_source(
                            this,
                            JsonContinuations::current_mut(cont),
                            DirectHandle::from_handle(feedback),
                        ));
                        if !Self::expect::<{ JsonToken::RBRACE as u8 }>(
                            this,
                            optional::from_value(MessageTemplate::JsonParseExpectedCommaOrRBrace),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the object.
                        let start = JsonContinuation::index(JsonContinuations::current_mut(cont));
                        let num_properties =
                            SmallVector::size(&raw const (*this).property_stack).wrapping_sub(start) as i32;
                        let mut table = HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::make(
                            Self::isolate(this),
                            num_properties as u32,
                            AllocationType::Young,
                            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                        );
                        for i in 0..num_properties {
                            let property =
                                SmallVector::index_mut(&raw mut (*this).property_stack, start.wrapping_add(i as usize))
                                    as *const JsonProperty;
                            let property_val_node = DirectHandle::from_handle(*SmallVector::index_mut(
                                property_val_node_stack,
                                start.wrapping_add(i as usize),
                            ));
                            let property_snapshot = DirectHandle::from_handle((*property).value);
                            let key: DirectHandle<String> = if (*property).string.is_index() {
                                Factory::uint32_to_string(Self::factory(this), (*property).string.index(), true)
                            } else {
                                DirectHandle::from_handle(<Self as MakeString>::make_string(
                                    this,
                                    &raw const (*property).string,
                                    Handle::<String>::new(),
                                ))
                            };
                            table = ObjectMultiHashTableBase::put(
                                Self::isolate(this),
                                table,
                                DirectHandle::from_direct_handle(key),
                                &array::<DirectHandle<Object>, 2> { __elems: [property_val_node, property_snapshot] },
                            );
                        }
                        SmallVector::resize_2(property_val_node_stack, start);
                        let mut t = JsonContinuations::pop_and_escape_with_val_node::<ObjectTwoHashTable, _>(
                            cont, value, table,
                        );
                        TupleObjectHandleHandle::assign_pair(
                            &mut tie_with_2_args::<_, _, TupleObjectHandleHandle>(&raw mut value, &raw mut val_node),
                            &raw mut t,
                        );
                        SmallVector::resize_2(&raw mut (*this).property_stack, start);
                        // Consume the produced object.
                        continue 'outer;
                    }
                    JsonContinuationType::ArrayElement => 'switch: {
                        // Store the previous element on the stack.
                        SmallVector::emplace_back(&raw mut (*this).element_stack, &raw mut value);
                        SmallVector::emplace_back(element_val_node_stack, &raw mut val_node);
                        // Break to start producing the subsequent element value.
                        if Self::check::<{ JsonToken::COMMA as u8 }, N2_3, N2_4>(this) {
                            break 'switch;
                        }
                        let start = JsonContinuation::index(JsonContinuations::current_mut(cont));
                        value = Self::build_json_array(this, start);
                        if !Self::expect::<{ JsonToken::RBRACK as u8 }>(
                            this,
                            optional::from_value(MessageTemplate::JsonParseExpectedCommaOrRBrack),
                        ) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the array.
                        let num_elements =
                            SmallVector::size(&raw const (*this).element_stack).wrapping_sub(start) as i32;
                        let val_node_and_snapshot_array =
                            DirectHandle::from_handle(FactoryBase::<Factory>::new_fixed_array(
                                Self::factory(this) as *mut FactoryBase<Factory>,
                                num_elements.wrapping_mul(2) as u32,
                                AllocationType::Young,
                                AllocationHint::new(),
                            ));
                        let raw_val_node_and_snapshot_array = val_node_and_snapshot_array.deref();
                        for i in 0..num_elements {
                            <TaggedArrayBase<FixedArray, Object>>::set_value(
                                raw_val_node_and_snapshot_array.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                                i.wrapping_mul(2) as u32,
                                (*SmallVector::index_mut(element_val_node_stack, start.wrapping_add(i as usize)))
                                    .deref_object(),
                                DEFAULT_MODE,
                            );
                            <TaggedArrayBase<FixedArray, Object>>::set_value(
                                raw_val_node_and_snapshot_array.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                                i.wrapping_mul(2).wrapping_add(1) as u32,
                                (*SmallVector::index_mut(
                                    &raw mut (*this).element_stack,
                                    start.wrapping_add(i as usize),
                                ))
                                .deref_object(),
                                DEFAULT_MODE,
                            );
                        }
                        SmallVector::resize_2(element_val_node_stack, start);
                        let mut t = JsonContinuations::pop_and_escape_with_val_node::<FixedArray, _>(
                            cont,
                            value,
                            val_node_and_snapshot_array,
                        );
                        TupleObjectHandleHandle::assign_pair(
                            &mut tie_with_2_args::<_, _, TupleObjectHandleHandle>(&raw mut value, &raw mut val_node),
                            &raw mut t,
                        );
                        SmallVector::resize_2(&raw mut (*this).element_stack, start);
                        // Consume the produced array.
                        continue 'outer;
                    }
                }
                // Done consuming a value. Produce next value.
                break;
            }
        }
    }
}

impl JsonParser<u8> {
    pub unsafe extern "C" fn update_pointers_callback_c(p0: *mut rt::c_void) { Self::update_pointers_callback(p0) }

    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        source: Handle<String>,
        script_details: OptionalScriptDetails,
    ) {
        (*this).isolate = isolate;
        (*this).object_constructor = Isolate::object_function((*this).isolate);
        (*this).original_source = source;
        (*this).source = Handle::new();
        (*this).script_details = script_details;
        (*this).parsed_val_node = MaybeHandle::new();
        SmallVector::construct::<{ INLINE_SIZE_128 }>(&raw mut (*this).element_stack);
        SmallVector::construct::<{ INLINE_SIZE_32 }>(&raw mut (*this).property_stack);
        SmallVector::construct::<{ INLINE_SIZE_64 }>(&raw mut (*this).double_elements);
        SmallVector::construct::<{ INLINE_SIZE_64 }>(&raw mut (*this).smi_elements);
        (*this).remaining_heuristic_internalizations =
            V8_FLAGS.json_parse_max_heuristically_internalized_strings.to_value();
        let mut start: usize = 0;
        let length = String::length(source.arrow().arrow()) as usize;
        if is_sliced_string_heap_object(source.deref().base) {
            let string = cast::<SlicedString, String, _, Tagged<SlicedString>>(source.deref());
            start = SlicedString::offset(string.arrow()) as usize;
            let mut parent = SlicedString::parent(string.arrow());
            if is_thin_string_heap_object(parent.base) {
                Tagged::assign::<InternalizedString, _>(
                    &raw mut parent,
                    ThinString::actual(cast::<ThinString, String, _, Tagged<ThinString>>(parent).arrow()),
                );
            }
            (*this).source = handle::<String, Tagged<String>>(parent, isolate);
        } else {
            (*this).source = String::flatten_isolate::<_, Handle<ConsString>>(isolate, source, AllocationType::Young);
        }
        // JsonParser with --shared-string-table is currently not supported on worker
        // threads due to known issues (see crbug.com/486551890).
        // We still allow fuzzers to explore this path further.
        if StringShape::new((*this).source.deref()).is_external() {
            (*this).chars = ExternalOneByteString::get_chars(
                cast::<ExternalOneByteString, String, _, Tagged<ExternalOneByteString>>((*this).source.deref()).arrow(),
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
                cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>((*this).source.deref()).arrow(),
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
        SmallVector::destroy(&raw mut (*this).smi_elements);
        SmallVector::destroy(&raw mut (*this).double_elements);
        SmallVector::destroy(&raw mut (*this).property_stack);
        SmallVector::destroy(&raw mut (*this).element_stack);
    }
}

impl JsonParser<u16> {
    pub unsafe extern "C" fn update_pointers_callback_c(p0: *mut rt::c_void) { Self::update_pointers_callback(p0) }

    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        source: Handle<String>,
        script_details: OptionalScriptDetails,
    ) {
        (*this).isolate = isolate;
        (*this).object_constructor = Isolate::object_function((*this).isolate);
        (*this).original_source = source;
        (*this).source = Handle::new();
        (*this).script_details = script_details;
        (*this).parsed_val_node = MaybeHandle::new();
        SmallVector::construct::<{ INLINE_SIZE_128 }>(&raw mut (*this).element_stack);
        SmallVector::construct::<{ INLINE_SIZE_32 }>(&raw mut (*this).property_stack);
        SmallVector::construct::<{ INLINE_SIZE_64 }>(&raw mut (*this).double_elements);
        SmallVector::construct::<{ INLINE_SIZE_64 }>(&raw mut (*this).smi_elements);
        (*this).remaining_heuristic_internalizations =
            V8_FLAGS.json_parse_max_heuristically_internalized_strings.to_value();
        let mut start: usize = 0;
        let length = String::length(source.arrow().arrow()) as usize;
        if is_sliced_string_heap_object(source.deref().base) {
            let string = cast::<SlicedString, String, _, Tagged<SlicedString>>(source.deref());
            start = SlicedString::offset(string.arrow()) as usize;
            let mut parent = SlicedString::parent(string.arrow());
            if is_thin_string_heap_object(parent.base) {
                Tagged::assign::<InternalizedString, _>(
                    &raw mut parent,
                    ThinString::actual(cast::<ThinString, String, _, Tagged<ThinString>>(parent).arrow()),
                );
            }
            (*this).source = handle::<String, Tagged<String>>(parent, isolate);
        } else {
            (*this).source = String::flatten_isolate::<_, Handle<ConsString>>(isolate, source, AllocationType::Young);
        }
        // JsonParser with --shared-string-table is currently not supported on worker
        // threads due to known issues (see crbug.com/486551890).
        // We still allow fuzzers to explore this path further.
        if StringShape::new((*this).source.deref()).is_external() {
            (*this).chars = ExternalTwoByteString::get_chars(
                cast::<ExternalTwoByteString, String, _, Tagged<ExternalTwoByteString>>((*this).source.deref()).arrow(),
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
                cast::<SeqTwoByteString, String, _, Tagged<SeqTwoByteString>>((*this).source.deref()).arrow(),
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
        SmallVector::destroy(&raw mut (*this).smi_elements);
        SmallVector::destroy(&raw mut (*this).double_elements);
        SmallVector::destroy(&raw mut (*this).property_stack);
        SmallVector::destroy(&raw mut (*this).element_stack);
    }
}
