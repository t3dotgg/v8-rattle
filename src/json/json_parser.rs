// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/json/json-parser.cc, src/json/json-parser.h

use std::marker::PhantomData;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, New, NewWithZone, just};
use crate::lib::algorithm::{CallWithFirst, Find, Invoke, __copy_impl, copy_ptr, find_2, find_if_3};
use crate::lib::array::array_2;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalScriptDetails, optional_2};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::system_error::errc_;
use crate::lib::tuple::tie_with_2_args;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::bit_field::{BIT_FIELD_MASK_2, BIT_FIELD_SHIFT_2, BitField, EscapeKindField};
use crate::src::base::bounds::is_in_range_u32_i32;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::arraysize;
use crate::src::base::small_vector::{NewWithObject, NewWithOther, SmallVector};
use crate::src::base::strings::hex_value;
use crate::src::base::vector::{Vector, vector_of_2, vector_of_with_size};
use crate::src::codegen::compiler::set_script_fields_from_details;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, LanguageMode, MinimumCapacity, NewJSObjectType,
    ScriptEventType, ShouldThrow, TAGGED_SIZE,
};
use crate::src::common::high_allocation_throughput_scope::HighAllocationThroughputScope;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::execution::Execution;
use crate::src::execution::frames::{DebuggableStackFrameIterator, FrameSummary};
use crate::src::execution::isolate::{Isolate, StackLimitCheck, maybe_return, stack_check};
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleString, Handle, HandleScope, Handle_2, direct_handle_tagged, handle,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::factory::{ArrayStorageAllocationMode, CopyChars, Factory};
use crate::src::heap::factory_base::{FactoryBase, NumberCacheMode};
use crate::src::heap::gc_callbacks::GCCallbacksInSafepoint;
use crate::src::heap::heap_allocator::AllocationRetryMode;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::init::v8::V8;
use crate::src::numbers::conversions::double_to_smi_integer;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::{cast, unchecked_cast_heap_object};
use crate::src::objects::descriptor_array::{DescriptorArray, FastIterableState};
use crate::src::objects::dictionary::{NumberDictionary, NumberDictionaryShape};
use crate::src::objects::elements_kind::{ElementsKind, is_fast_elements_kind};
use crate::src::objects::field_index::{FieldIndex, FieldIndexEncoding};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
use crate::src::objects::hash_table::{HashTable, ObjectMultiHashTableBase, ObjectMultiHashTableShape, ObjectTwoHashTable};
use crate::src::objects::heap_object::{
    HeapObject, is_heap_number, is_heap_number_heap_object, is_js_function, is_js_object, is_js_receiver, is_script,
    is_sliced_string_heap_object, is_string, is_symbol_heap_object, is_thin_string_heap_object,
};
use crate::src::objects::instance_type::is_two_byte_string_map;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_data_object_builder::{
    FoldedMutableHeapNumberAllocation, FoldedMutableHeapNumberAllocator, HeapNumberMode, JSDataObjectBuilder,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver, should_convert_to_slow_elements};
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{is_heap_object, is_smi_object};
use crate::src::objects::objects::{Object, WriteBarrierMode, is_callable};
use crate::src::objects::oddball_predicates::{is_the_hole_object, is_undefined_object};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{ENUMERABLE_STRINGS, NONE, PropertyLocation};
use crate::src::objects::script::Script;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    CompareCharsEqual, EqualityType, ExternalOneByteString, ExternalTwoByteString, InternalizedString,
    OneByteStringKey, SeqOneByteString, SeqOneByteSubStringKey, SeqTwoByteString, SlicedString, String, StringShape,
    ThinString, TwoByteStringKey,
};
use crate::src::objects::string_table::ShortStringCache;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion, TaggedUnionSwissNameDictionary, make_weak,
};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck_ge;
use crate::src::strings::char_predicates::{ascii_alpha_to_lower, is_decimal_digit};
use crate::src::strings::unicode::{Latin1, Utf16};
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::memcopy::copy_chars_u8_u8;
use crate::src::utils::utils::{
    CompareCharsEqualUnsigned, compare_chars_equal, compare_chars_equal_i8, compare_chars_equal_i8_2, printf,
    try_add_array_index_char_u16, try_add_array_index_char_u32, try_add_array_index_char_u8,
};
use crate::third_party::fast_float::src::include::fast_float::ascii_number::{
    is_made_of_four_digits_fast, parse_four_digits_unrolled, read4_to_u32,
};
use crate::third_party::fast_float::src::include::fast_float::float_common::{
    chars_format_, parse_options, parse_options_t,
};
use crate::third_party::fast_float::src::include::fast_float::parse_number::from_chars_advanced_const;
use crate::third_party::highway::src::hwy::ops::generic_ops::{eq, gt, lt};
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{
    all_false, find_known_first_true, load_u, or_mask128, set_u16, set_u8, store_u,
};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::instance_type::is_one_byte_string_map};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonString {
    pub start: u32,
    pub length: u32,
    /// Not bit fields, so that all four are written with one store.
    pub needs_conversion: bool,
    pub internalize: bool,
    pub has_escape: bool,
    pub is_index: bool,
}

impl JsonString {
    #[inline(always)]
    pub unsafe fn index_value(&self) -> Ptr<u32> { Ptr::new(&raw const self.start as *mut u32) }
}

impl JsonString {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { start: 0, length: 0, needs_conversion: false, internalize: false, has_escape: false, is_index: false }
    }

    #[inline]
    pub unsafe fn with_index(index: u32) -> Self {
        let this = Self {
            start: 0,
            length: 0,
            needs_conversion: false,
            internalize: false,
            has_escape: false,
            is_index: true,
        };
        *this.index_value().m() = index;
        this
    }

    #[inline]
    pub unsafe fn with_start(
        start: u32,
        length: u32,
        needs_conversion: bool,
        internalize: bool,
        has_escape: bool,
    ) -> Self {
        Self { start, length, needs_conversion, internalize, has_escape, is_index: false }
    }

    #[inline]
    // DCHECK(!is_index);
    pub unsafe fn internalize(self) -> bool { self.internalize }

    #[inline]
    // DCHECK(!is_index);
    pub unsafe fn needs_conversion(self) -> bool { self.needs_conversion }

    #[inline]
    // DCHECK(!is_index);
    pub unsafe fn has_escape(self) -> bool { self.has_escape }

    #[inline]
    // DCHECK(!is_index);
    pub unsafe fn start(self) -> u32 { self.start }

    #[inline]
    // DCHECK(!is_index);
    pub unsafe fn length(self) -> u32 { self.length }

    #[inline]
    // DCHECK(is_index);
    pub unsafe fn index(self) -> u32 { *self.index_value() }

    #[inline]
    pub unsafe fn is_index(self) -> bool { self.is_index }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonProperty {
    pub string: JsonString,
    pub value: Handle<Object>,
}

impl JsonProperty {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { string: JsonString::new(), value: Handle::new() };
        unreachable!()
    }

    #[inline]
    pub unsafe fn with_string(string: JsonString) -> Self { Self { string, value: Handle::new() } }

    #[inline]
    pub unsafe fn with_string_and_value(string: JsonString, value: Handle<Object>) -> Self { Self { string, value } }
}

rt::forward!(JsonProperty as New: new() -> Self = Self::new);
rt::forward!(JsonProperty as NewWithOther<JsonString>: new(string: JsonString) -> Self = Self::with_string);
rt::forward!(JsonProperty as NewWithObject<JsonString, Handle<Object>>: new(string: JsonString, value: Handle<Object>) -> Self = Self::with_string_and_value);

/// The maps of objects that JSON.parse created, in a WeakFixedArray in the
/// native context. Most JSON has the same few shapes again and again: an object
/// at the same place and with the same first key as an earlier one probably has
/// the same map. An entry is a hash of these two, as a Smi, and the map.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonMapCache {
    pub _empty: u8,
}

impl JsonMapCache {
    pub const SIZE_LOG2: i32 = 6;

    pub const ENTRY_SIZE: i32 = 2;

    pub const LENGTH: i32 = Self::ENTRY_SIZE << Self::SIZE_LOG2;

    #[inline]
    pub unsafe fn entry_for(hash: u32) -> i32 {
        (hash.wrapping_shr((32 - Self::SIZE_LOG2) as u32) as i32).wrapping_mul(Self::ENTRY_SIZE)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParseInternalizer {
    pub isolate: Ptr<Isolate>,
    pub reviver: Handle_2<JSReceiver>,
    pub source: Handle_2<String>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReviverMode {
    /// Two-arg reviver callback, no context argument.
    WithoutContext,
    /// Three-arg reviver callback, context argument has no
    /// source property.
    WithoutSource,
    /// Three-arg reviver callback, context object has source
    /// property.
    WithSource,
}

impl JsonParseInternalizer {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, reviver: Handle_2<JSReceiver>, source: Handle_2<String>) -> Self {
        Self { isolate, reviver, source }
    }
}

impl ReviverMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::WithSource as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JsonParseInternalizer {
    #[inline]
    pub unsafe fn no_source(old_mode: ReviverMode) -> ReviverMode {
        if matches!(old_mode, ReviverMode::WithSource) {
            return ReviverMode::WithoutSource;
        }
        old_mode
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JsonToken {
    NUMBER,
    STRING,
    LBRACE,
    RBRACE,
    LBRACK,
    RBRACK,
    TRUE_LITERAL,
    FALSE_LITERAL,
    NULL_LITERAL,
    WHITESPACE,
    COLON,
    COMMA,
    ILLEGAL,
    EOS,
}

/// Caches `JsonParser::cursor` in a local variable during hot scanning loops
/// and writes it back on exit. Because `LocalCursor` does not escape the
/// function, Scalar Replacement of Aggregates (SROA) breaks the struct into
/// scalar values and keeps `cursor` in a register on the fast path.
///
/// Updating `this->cursor` directly forces memory loads and stores in the loop
/// for two reasons:
/// 1. Each fast-path step can bail out to cold helper methods on `this` that
///    read `this->cursor`. Clang will not sink a memory store out of the hot
///    loop into those cold bailout paths (Partial Dead Store Elimination), so
///    updating `this->cursor` directly writes to memory before every branch.
/// 2. V8 builds with `-fno-strict-aliasing` and `this` escapes, so Clang cannot
///    prove that other writes in the loop (such as allocating a Handle or
///    pushing to `property_stack`) do not alias `this->cursor`.
///
/// Helpers taking `LocalCursor&` must be `V8_INLINE` so `LocalCursor` stays in a
/// register. Before calling a method that uses `this->cursor` directly or may
/// trigger GC (which updates `this->cursor` if the input string moves), use
/// `Suspend()` to write the local cursor back beforehand and reload it after, or
/// `Release()` when exiting `LocalCursor`'s scope without using it again.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalCursor<Char> {
    pub cursor_ref: Ptr<Ptr<Char>>,
    pub cursor: Ptr<Char>,
}

/// Flushes the local cursor to `JsonParser::cursor` on construction and
/// reloads it on destruction for calls that access `JsonParser::cursor` or
/// may trigger GC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SuspendScope<Char> {
    pub cursor: Ptr<LocalCursor<Char>>,
}

impl<Char: Copy> SuspendScope<Char> {
    #[inline(always)]
    pub unsafe fn new(cursor: Ptr<LocalCursor<Char>>) -> Self {
        let this = Self { cursor };
        this.cursor.flush();
        this
    }

    #[inline(always)]
    pub unsafe fn destroy(&self) { self.cursor.reload(); }
}

impl<Char: Copy> rt::Destroy for SuspendScope<Char> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SuspendScope<Char>) { SuspendScope::<Char>::destroy(&*this) }
}

impl<Char: Copy> LocalCursor<Char> {
    #[inline(always)]
    pub unsafe fn new(cursor: Ptr<Ptr<Char>>) -> Self { Self { cursor_ref: cursor, cursor: *cursor } }

    #[inline(always)]
    pub unsafe fn destroy(&self) {
        if !self.cursor_ref.is_null() {
            *self.cursor_ref.m() = self.cursor;
        }
    }

    #[inline(always)]
    pub unsafe fn flush(&self) {
        // DCHECK_NOT_NULL(cursor_ref);
        *self.cursor_ref.m() = self.cursor;
    }

    #[inline(always)]
    pub unsafe fn reload(&self) {
        // DCHECK_NOT_NULL(cursor_ref);
        self.m().cursor = *self.cursor_ref;
    }

    #[inline(always)]
    pub unsafe fn release(&self) {
        self.flush();
        self.m().cursor_ref = Ptr::null();
    }

    #[inline(always)]
    pub unsafe fn suspend(&self, ret: Ptr<SuspendScope<Char>>) { *ret.m() = SuspendScope::new(self.p()); }

    #[inline(always)]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        // DCHECK_NOT_NULL(cursor_ref);
        self.m().cursor = self.cursor.add(1);
        self.p()
    }

    #[inline(always)]
    pub unsafe fn post_inc(&self, p1: i32) -> Ptr<Char> {
        // DCHECK_NOT_NULL(cursor_ref);
        let v = self.cursor;
        self.m().cursor = v.add(1);
        v
    }

    #[inline(always)]
    pub unsafe fn add_assign(&self, n: isize) -> Ptr<Self> {
        // DCHECK_NOT_NULL(cursor_ref);
        self.m().cursor = self.cursor.offset(n);
        self.p()
    }

    #[inline(always)]
    // DCHECK_NOT_NULL(cursor_ref);
    pub unsafe fn deref(&self) -> Char { *self.cursor }

    #[inline(always)]
    // DCHECK_NOT_NULL(cursor_ref);
    pub unsafe fn to_ptr_ref(&self) -> Ptr<Ptr<Char>> { self.cursor.p() }
}

impl LocalCursor<u8> {
    #[inline(always)]
    pub unsafe fn assign(&self, cursor: Ptr<u8>) -> Ptr<Self> {
        // DCHECK_NOT_NULL(cursor_ref);
        self.m().cursor = cursor;
        self.p()
    }
}

impl<Char: Copy> rt::Destroy for LocalCursor<Char> {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalCursor<Char>) { LocalCursor::<Char>::destroy(&*this) }
}

/// A json parser.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser<Char> {
    pub isolate: Ptr<Isolate>,
    pub next: JsonToken,
    /// Indicates whether the bytes underneath source can relocate during GC.
    pub chars_may_relocate: bool,
    pub object_constructor: Handle_2<JSFunction>,
    pub original_source: Handle_2<String>,
    pub source: Handle_2<String>,
    /// Script details for error reporting. When provided, error Script
    /// objects will use this information instead of inferring from the
    /// stack frame.
    pub script_details: OptionalScriptDetails,
    /// The parsed value's source to be passed to the reviver, if the reviver is
    /// callable.
    pub parsed_val_node: MaybeHandle<Object>,
    /// Inline capacities sized to avoid heap reallocations on medium-sized JSON
    /// arrays and objects (~100 elements) while keeping the stack-allocated
    /// JsonParser modest (~2.5 KiB of inline buffers; JsonParser is not
    /// instantiated recursively).
    pub element_stack: SmallVector<Handle<Object>, 128>,
    pub property_stack: SmallVector<JsonProperty, 32>,
    pub double_elements: SmallVector<f64, 64>,
    pub smi_elements: SmallVector<i32, 64>,
    /// Cached pointer to the raw chars in source. In case source is on-heap, we
    /// register an UpdatePointers callback. For this reason, chars, cursor and
    /// end should never be locally cached across a possible allocation. The scope
    /// in which we cache chars has to be guarded by a DisallowGarbageCollection
    /// scope.
    pub cursor: Ptr<Char>,
    pub end: Ptr<Char>,
    pub chars: Ptr<Char>,
    /// Remaining budget for heuristic internalization of non-key, short one-byte
    /// strings.
    pub remaining_heuristic_internalizations: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonContinuation<Char> {
    pub scope: HandleScope,
    pub max_index: u32,
    pub elements: u32,
    /// True if parse_fast_json_object_properties matched all property keys against
    /// the feedback map in exact sequence with no trailing properties. Used by
    /// build_json_object for direct layout allocation.
    pub fast_keys_matched: bool,
    pub type_and_index: u32,
    pub _of: PhantomData<Char>,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JsonContinuationType {
    Return,
    ObjectProperty,
    ArrayElement,
}

impl JsonContinuationType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw_u8(number: u8) -> Self {
        if number > Self::ArrayElement as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }

    #[inline(always)]
    pub const fn from_raw_u16(number: u8) -> Self {
        if number > Self::ArrayElement as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl<Char: Copy> JsonContinuation<Char> {
    #[inline(always)]
    pub unsafe fn new(isolate: Ptr<Isolate>, type_: JsonContinuationType, index: usize) -> Self {
        Self {
            scope: HandleScope::new(isolate),
            max_index: 0,
            elements: 0,
            fast_keys_matched: false,
            type_and_index: <BitField<JsonContinuationType, 0, 2>>::encode(type_)
                | <BitField<usize, 2, 30>>::encode::<{ <BitField<usize, 2, 30>>::MAX }, { BIT_FIELD_SHIFT_2 }>(index),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn set_type<const N: u32>(&self, type_: JsonContinuationType) {
        self.m().type_and_index = <BitField<JsonContinuationType, 0, 2>>::update::<N, 0, 0>(self.type_and_index, type_);
    }

    #[inline]
    pub unsafe fn index(&self) -> usize {
        <BitField<usize, 2, 30>>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(self.type_and_index)
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            scope: HandleScope::new_move(other.scope.p()),
            max_index: other.max_index,
            elements: other.elements,
            fast_keys_matched: other.fast_keys_matched,
            type_and_index: other.type_and_index,
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.scope.assign_move(other.scope.p());
        self.m().max_index = other.max_index;
        self.m().elements = other.elements;
        self.m().fast_keys_matched = other.fast_keys_matched;
        self.m().type_and_index = other.type_and_index;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.scope.destroy(); }
}

impl JsonContinuation<u8> {
    #[inline]
    pub unsafe fn type_(&self) -> JsonContinuationType {
        <BitField<JsonContinuationType, 0, 2>>::decode(self.type_and_index)
    }
}

impl JsonContinuation<u16> {
    #[inline]
    pub unsafe fn type_(&self) -> JsonContinuationType {
        <BitField<JsonContinuationType, 0, 2>>::decode_json_continuation_type(self.type_and_index)
    }
}

impl<Char: Copy> rt::Destroy for JsonContinuation<Char> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonContinuation<Char>) { JsonContinuation::<Char>::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonContinuations<Char> {
    pub isolate: Ptr<Isolate>,
    pub stack: vector<JsonContinuation<Char>, allocator<JsonContinuation<Char>>>,
    pub cont: JsonContinuation<Char>,
    pub _of: PhantomData<Char>,
}

impl<Char: Copy> JsonContinuations<Char> {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>)
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
    {
        self.m().isolate = isolate;
        self.m().stack = vector::<JsonContinuation<Char>, allocator<JsonContinuation<Char>>>::new();
        self.m().cont = JsonContinuation::<Char>::new(isolate, JsonContinuationType::Return, 0);
        self.stack.reserve_2(16);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        while !self.stack.empty() {
            self.pop();
        }
        self.cont.destroy();
        self.stack.destroy_2();
    }

    #[inline]
    pub unsafe fn make(&self, type_: JsonContinuationType, index: usize)
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
    {
        self.stack.emplace_back_with_arg_2::<JsonContinuation<Char>, JsonContinuation<Char>>(self.cont.p());
        self.cont.assign_move(Ptr::to(&mut rt::scoped(JsonContinuation::<Char>::new(self.isolate, type_, index)).0));
    }

    #[inline]
    pub unsafe fn close_and_escape(&self, value: Handle<Object>) -> Handle<Object> {
        self.cont.scope.close_and_escape_handle::<_, TaggedObject>(value)
    }

    #[inline]
    pub unsafe fn close_and_escape_with_val_node(
        &self,
        value: Handle<Object>,
        val_node: Handle<Object>,
    ) -> pair<Handle<Object>, Handle<Object>> {
        let raw_val_node = val_node.deref_object();
        let escaped_value = self.cont.scope.close_and_escape_handle::<_, TaggedObject>(value);
        let escaped_val_node = self
            .cont
            .scope
            .close_and_escape_handle::<_, TaggedObject>(handle::<_, Handle<Object>>(raw_val_node, self.isolate));
        pair::with_u1(escaped_value, escaped_val_node)
    }

    /// Pops the current continuation (closing its HandleScope) and recreates the
    /// handle(s) in the restored parent HandleScope. Using close_and_escape
    /// followed by Pop would redundantly close the current HandleScope twice (or
    /// three times when escaping two handles).
    #[inline]
    pub unsafe fn pop_and_escape(&self, value: Handle<Object>) -> Handle<Object> {
        let raw_value = value.deref_object();
        self.pop();
        handle(raw_value, self.isolate)
    }

    #[inline]
    pub unsafe fn pop_and_escape_with_val_node(
        &self,
        value: Handle<Object>,
        val_node: DirectHandle<FixedArray>,
    ) -> pair<Handle<Object>, Handle_2<FixedArray>> {
        let raw_value = value.deref_object();
        let raw_val_node = val_node.deref();
        self.pop();
        pair::with_u1(
            handle::<_, Handle<Object>>(raw_value, self.isolate),
            handle::<_, Handle_2<FixedArray>>(raw_val_node, self.isolate),
        )
    }

    #[inline]
    pub unsafe fn pop_and_escape_with_val_node_object_two_hash_table(
        &self,
        value: Handle<Object>,
        val_node: Handle_2<ObjectTwoHashTable>,
    ) -> pair<Handle<Object>, Handle_2<ObjectTwoHashTable>> {
        let raw_value = value.deref_object();
        let raw_val_node = val_node.deref();
        self.pop();
        pair::with_u1(
            handle::<_, Handle<Object>>(raw_value, self.isolate),
            handle::<_, Handle_2<ObjectTwoHashTable>>(raw_val_node, self.isolate),
        )
    }

    #[inline]
    pub unsafe fn current_mut(&self) -> Ptr<JsonContinuation<Char>> { self.cont.p() }

    #[inline]
    pub unsafe fn current(&self) -> Ptr<JsonContinuation<Char>> { self.cont.p() }

    #[inline]
    pub unsafe fn has_array_feedback(&self, element_stack_size: usize) -> bool
    where
        JsonContinuation<Char>: Type,
    {
        !self.stack.empty()
            && matches!(<JsonContinuation<Char> as Type>::type_(&self.stack.back()), JsonContinuationType::ArrayElement)
            && self.stack.back().index() < element_stack_size
    }

    #[inline]
    pub unsafe fn pop(&self) {
        // DCHECK(!stack.empty());
        self.cont.assign_move(self.stack.back_mut());
        self.stack.pop_back_2();
    }
}

impl<Char: Copy> rt::Destroy for JsonContinuations<Char> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonContinuations<Char>) { JsonContinuations::<Char>::destroy(&*this) }
}

impl<Char: Copy> JsonParser<Char> {
    #[inline]
    pub unsafe fn check_raw_json(isolate: Ptr<Isolate>, source: Handle_2<String>) -> bool
    where
        Self: rt::Destroy
            + Construct
            + ScanJsonString
            + ParseJsonNumberAsDoubleOrSmi
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + CurrentCharacter,
        Char: GetTokenForCharacter,
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
    {
        rt::object!(
            Self,
            t = <Self as Construct>::construct(isolate, source, OptionalScriptDetails::from_nullopt_t(NULLOPT))
        );
        t.parse_raw_json()
    }

    #[inline]
    pub unsafe fn advance(&self) { self.m().cursor = self.cursor.add(1); }

    #[inline]
    pub unsafe fn next_character(&self) -> u32
    where
        Self: CurrentCharacter,
    {
        self.advance();
        <Self as CurrentCharacter>::current_character(self)
    }

    #[inline]
    pub unsafe fn consume(&self, token: JsonToken) {
        // DCHECK_EQ(peek(), token);
        self.advance();
    }

    #[inline(always)]
    pub unsafe fn is_next_token_eos(&self, cursor: Ptr<Char>) -> bool { cursor == self.end }

    #[inline(always)]
    pub unsafe fn check<const TOKEN: u8, const N: u8, const M: u16>(&self) -> bool
    where
        Self: IsNextToken<Char, TOKEN, N, M> + SkipWhitespace<Char>,
        Char: GetTokenForCharacter,
    {
        rt::scoped!(LocalCursor<Char>, cursor = LocalCursor::new(self.cursor.p()));
        self.check_with_cursor::<TOKEN, N, M>(cursor.p())
    }

    #[inline]
    pub unsafe fn expect<const TOKEN: u8>(&self, error_message: optional_2<MessageTemplate>) -> bool
    where
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        Self: GetErrorMessageWithEllipses + CalculateFileLocation,
    {
        if self.peek() as u8 == TOKEN {
            self.advance();
            return true;
        }
        self.report_unexpected_token(self.peek(), error_message);
        false
    }

    #[inline(always)]
    pub unsafe fn expect_next<const TOKEN: u8, const N: u8, const M: u16>(
        &self,
        error_message: optional_2<MessageTemplate>,
    ) -> bool
    where
        Self: Check<Char, TOKEN, N, M> + GetErrorMessageWithEllipses + CalculateFileLocation,
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
    {
        rt::scoped!(LocalCursor<Char>, cursor = LocalCursor::new(self.cursor.p()));
        self.expect_next_local_cursor::<TOKEN, N, M>(cursor.p(), error_message)
    }

    #[inline(always)]
    pub unsafe fn scan_literal<const N: usize>(&self, s: Ptr<[i8; N]>) -> bool
    where
        Self: ScanLiteral<Char, N>,
    {
        rt::scoped!(LocalCursor<Char>, cursor = LocalCursor::new(self.cursor.p()));
        <Self as ScanLiteral<Char, N>>::scan_literal(self, cursor.p(), s)
    }

    #[inline]
    pub unsafe fn get_key_chars(&self, key: JsonString) -> Vector<Char> {
        // For escaped keys the source range starting at `key.start()` holds the raw
        // (undecoded) characters while `key.length()` is the decoded length, so the
        // bytes here do not represent the actual decoded key. Return an empty
        // vector to signal that the byte-compare transition fast path must be
        // skipped (see JSDataObjectBuilder::try_fast_transition_to_property_key).
        if key.has_escape() {
            return Vector::new();
        }
        Vector::with_data(self.chars.offset(key.start() as isize), key.length() as usize)
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn factory(&self) -> Ptr<Factory> { self.isolate.factory() }

    #[inline]
    pub unsafe fn roots(&self) -> ReadOnlyRoots { ReadOnlyRoots::from_isolate(self.isolate) }

    #[inline]
    pub unsafe fn object_constructor(&self) -> DirectHandle<JSFunction> {
        DirectHandle::from_handle(self.object_constructor)
    }

    #[inline]
    pub unsafe fn update_pointers_callback(parser: Ptr<rt::c_void>)
    where
        Self: UpdatePointers,
    {
        <Self as UpdatePointers>::update_pointers(&parser.cast::<Self>());
    }

    #[inline]
    // DCHECK_LE(cursor, end);
    pub unsafe fn is_at_end(&self) -> bool { self.cursor == self.end }

    #[inline]
    pub unsafe fn remaining_chars(&self) -> usize { rt::ptr_diff(self.end, self.cursor) as usize }

    #[inline]
    pub unsafe fn position(&self) -> u32 { rt::ptr_diff(self.cursor, self.chars) as u32 }

    pub unsafe fn is_special_string(&self) -> bool
    where
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
    {
        // The special cases are undefined, NaN, Infinity, and {} being passed to the
        // parse method
        let offset: i32 = if is_sliced_string_heap_object(self.original_source.deref().base) {
            (*cast::<SlicedString, String, _, Tagged<SlicedString>>(self.original_source.deref()).arrow()).offset()
        } else {
            0
        };
        let length = self.original_source.length() as usize;
        match length {
            15 => compare_chars_equal_i8(
                self.chars.offset(offset as isize),
                c"[object Object]".p(),
                c"[object Object]".to_bytes_with_nul().len() - 1,
            ),
            9 => compare_chars_equal_i8(
                self.chars.offset(offset as isize),
                c"undefined".p(),
                c"undefined".to_bytes_with_nul().len() - 1,
            ),
            8 => compare_chars_equal_i8(
                self.chars.offset(offset as isize),
                c"Infinity".p(),
                c"Infinity".to_bytes_with_nul().len() - 1,
            ),
            3 => compare_chars_equal_i8(
                self.chars.offset(offset as isize),
                c"NaN".p(),
                c"NaN".to_bytes_with_nul().len() - 1,
            ),
            _ => false,
        }
    }

    pub unsafe fn look_up_error_message_for_json_token(
        &self,
        token: JsonToken,
        arg: Ptr<DirectHandle<Object, Handle<Object>>>,
        arg2: Ptr<DirectHandle<Object, Handle<Object>>>,
        pos: i32,
    ) -> MessageTemplate
    where
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        Self: GetErrorMessageWithEllipses,
    {
        let mut message = MessageTemplate::None;
        match token {
            JsonToken::EOS => {
                message = MessageTemplate::JsonParseUnexpectedEOS;
            }
            JsonToken::NUMBER => {
                message = MessageTemplate::JsonParseUnexpectedTokenNumber;
            }
            JsonToken::STRING => {
                message = MessageTemplate::JsonParseUnexpectedTokenString;
            }
            _ => {
                // Output entire string without ellipses and don't provide the token
                // that was unexpected because it makes the error messages more confusing
                if self.is_special_string() {
                    *arg.m() = DirectHandle::from_handle_string(self.original_source);
                    message = MessageTemplate::JsonParseShortString;
                } else {
                    message =
                        <Self as GetErrorMessageWithEllipses>::get_error_message_with_ellipses(self, arg, arg2, pos);
                }
            }
        }
        message
    }

    /// Mark that a parsing error has happened at the current token.
    pub unsafe fn report_unexpected_token(&self, token: JsonToken, error_message: optional_2<MessageTemplate>)
    where
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        Self: GetErrorMessageWithEllipses + CalculateFileLocation,
    {
        // Some exception (for example stack overflow) was already thrown.
        if self.isolate.has_exception() {
            return;
        }
        // Parse failed. Current character is the unexpected token.
        let factory = self.factory();
        let offset: i32 = if is_sliced_string_heap_object(self.original_source.deref().base) {
            (*cast::<SlicedString, String, _, Tagged<SlicedString>>(self.original_source.deref()).arrow()).offset()
        } else {
            0
        };
        let pos = (self.position() as i32).wrapping_sub(offset);
        let mut arg = DirectHandle::<Object, Handle<Object>>::new();
        let mut arg2 = DirectHandle::<Object, Handle<Object>>::new();
        let mut arg3 = DirectHandle::<Object, Handle<Object>>::new();
        let message: MessageTemplate = if error_message.to_bool() {
            *error_message.value_mut()
        } else {
            self.look_up_error_message_for_json_token(token, arg.p(), arg2.p(), pos)
        };
        if arg.is_null() && !matches!(message, MessageTemplate::JsonParseUnexpectedEOS) {
            arg = DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(direct_handle_tagged(
                Smi::from_int(pos),
                self.isolate(),
            ));
            <Self as CalculateFileLocation>::calculate_file_location(self, arg2.p(), arg3.p());
        }
        let script =
            factory.new_script(DirectHandleString::from_handle_string(self.original_source), ScriptEventType::Create);
        // DCHECK_IMPLIES(isolate->needs_source_positions(), script->has_line_ends());
        if self.script_details.base.has_value_2() {
            let details = self.script_details.value_mut();
            script.set_origin_options(details.origin_options);
            let mut no_gc = DisallowGarbageCollection::new();
            set_script_fields_from_details(self.isolate, script.deref(), details, no_gc.p());
        } else {
            rt::local!(it = DebuggableStackFrameIterator::construct(self.isolate));
            if !it.done() && it.is_javascript() {
                rt::object!(FrameSummary, summary = it.get_top_valid_frame());
                script.set_eval_from_shared(
                    summary.as_java_script().function().shared(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                if is_script(summary.script().deref_object()) {
                    script.set_origin_options(
                        cast::<Script, Object, _, Tagged<Script>>(summary.script().deref_object()).origin_options(),
                    );
                }
            }
        }
        // We should sent compile error event because we compile JSON object in
        // separated source file.
        self.isolate().debug().on_compile_error(DirectHandle::from_handle(script));
        rt::local!(location = MessageLocation::construct_with_script(script, pos, pos.wrapping_add(1)));
        let mut args: [DirectHandle<Object, Handle<Object>>; 3] = [arg, arg2, arg3];
        let mut num_args: usize = 0;
        while num_args < arraysize!(args)
            && !(*args.p().cast::<DirectHandle<Object, Handle<Object>>>().add(num_args)).is_null()
        {
            num_args += 1;
        }
        self.isolate().throw_at(
            DirectHandle::from_handle(factory.new_syntax_error_with_args_object(
                message,
                vector_of_with_size::<DirectHandle<Object, Handle<Object>>>(args.p().cast(), num_args).to_vector(),
            )),
            location,
        );
        // Move the cursor to the end so we won't be able to proceed parsing.
        self.m().cursor = self.end;
    }

    /// Mark that a parsing error has happened at the current character.
    pub unsafe fn report_unexpected_character(&self, c: u32)
    where
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        Self: GetErrorMessageWithEllipses + CalculateFileLocation,
    {
        let mut token = JsonToken::ILLEGAL;
        if c == END_OF_STRING {
            token = JsonToken::EOS;
        } else if c <= Latin1::MAX_CHAR as u32 {
            token = *ONE_CHAR_JSON_TOKENS.p().cast::<JsonToken>().offset(c as isize);
        }
        self.report_unexpected_token(token, optional_2::from_nullopt_t(NULLOPT));
    }

    /// Parse a string containing a single JSON value.  If
    /// collect_source_strings is true then we also build the data structures
    /// for the reviver callback.  This includes both the source strings for
    /// primitive values, and also the val_nodes for non-primitive objects, used
    /// for detecting whether the user has changed the deserialized 'this'
    /// object that was implicitly passed to the reviver key-value callback.
    pub unsafe fn parse_json<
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
        &self,
        should_track_json_source: bool,
    ) -> MaybeHandle<Object>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Char: Invoke<Char, Ptr<Char>> + GetTokenForCharacter,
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
            + IsNextToken<Char, { JsonToken::STRING as u8 }, N2_5, N2_6>
            + ParseFastJsonString<Char>
            + HashObjectStart
            + PlaceOf
            + FastQuotedKeyMatch<Char>
            + FastKeyMatch<Char>
            + ParseFastJsonPropertyValue<Char>,
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        JsonContinuation<Char>: Type,
        Ptr<u8>: CompareCharsEqual<Char> + CompareCharsEqualUnsigned<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        let mut result = Handle::<Object>::new();
        if should_track_json_source {
            if !self
                .parse_json_value_should_track_json_source::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>()
                .to_2(result.p())
            {
                // DCHECK((isolate)->has_exception());
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
        } else if !self
            .parse_json_value_recursive_parse_json_closure::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(
                Ptr::to(&mut ParseJsonClosure::<Char> { _empty: 0, _of: PhantomData }),
                Handle_2::new(),
            )
            .to_2(result.p())
        {
            // DCHECK((isolate)->has_exception());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !self.expect_next::<{ JsonToken::EOS as u8 }, 0, 0>(optional_2::from_value(
            MessageTemplate::JsonParseUnexpectedNonWhiteSpaceCharacter,
        )) {
            return MaybeHandle::<Object>::new();
        }
        if self.isolate.has_exception() {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle_2(result)
    }

    #[inline(always)]
    pub unsafe fn peek(&self) -> JsonToken {
        // Check that the next token was scanned before using peek().
        // DCHECK_IMPLIES(!is_at_end(), GetTokenForCharacter(CurrentCharacter()) == next);
        self.next
    }

    /// The JSON lexical grammar is specified in the ECMAScript 5 standard,
    /// section 15.12.1.1. The only allowed whitespace characters between tokens
    /// are tab, carriage-return, newline and space.
    pub unsafe fn get_next_non_whitespace_token(&self)
    where
        Char: Invoke<Char, Ptr<Char>> + GetTokenForCharacter,
    {
        let mut local_next = JsonToken::EOS;
        self.m().cursor = find_if_3(self.cursor, self.end, {
            let local_next = local_next.p();
            move |c: Char| -> bool {
                let current = <Char as GetTokenForCharacter>::get_token_for_character(c);
                let result = !matches!(current, JsonToken::WHITESPACE);
                if result {
                    *local_next.m() = current;
                }
                result
            }
        });
        self.m().next = local_next;
    }

    pub unsafe fn scan_unicode_character(&self) -> u32
    where
        Self: CurrentCharacter,
    {
        let mut value: u32 = 0;
        for _ in 0..4i32 {
            let digit = hex_value(self.next_character());
            if digit < 0 {
                return INVALID_UNICODE_CHARACTER;
            }
            value = value.wrapping_mul(16).wrapping_add(digit as u32);
        }
        value
    }

    /// These do the same as the functions of the Factory. They are inlined, since
    /// a parser does little else than to create small objects.
    #[inline(always)]
    pub unsafe fn allocate_young(&self, size: i32) -> TaggedHeapObject {
        self.isolate.heap_mut().allocator().allocate_raw_with::<{ AllocationRetryMode::RetryOrFail as u32 }>(
            size,
            AllocationType::Young,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        )
    }

    #[inline(always)]
    pub unsafe fn new_fixed_array(
        &self,
        length: u32,
        element: Ptr<BuildJsonArrayClosure<Char>>,
    ) -> Handle_2<FixedArray> {
        // DCHECK_LT(0, length);
        let result: Handle_2<FixedArray> = if length <= MAX_INLINE_ARRAY_LENGTH {
            let object = self.allocate_young(<TaggedArrayBase<FixedArray, Object>>::size_for(length as i32));
            object.set_map_after_allocation(
                self.isolate,
                Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(self.isolate).fixed_array_map()),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            let array = unchecked_cast_heap_object::<Tagged<FixedArray>>(object);
            array.set_length(length);
            handle::<_, Handle_2<FixedArray>>(array, self.isolate)
        } else {
            self.factory().new_fixed_array(length, AllocationType::Young, AllocationHint::new())
        };
        let no_gc = DisallowGarbageCollection::new();
        let array = result.deref();
        rt::object!(WriteBarrierModeScope, mut mode = array.get_write_barrier_mode(no_gc));
        for i in 0..length {
            array.set_value(i, element.call(i), mode.deref());
        }
        result
    }

    #[inline(always)]
    pub unsafe fn new_fixed_array_parse_json_array_closure(
        &self,
        length: u32,
        element: Ptr<JsonParserParseJsonArrayClosure<Char>>,
    ) -> Handle_2<FixedArray> {
        // DCHECK_LT(0, length);
        let result: Handle_2<FixedArray> = if length <= MAX_INLINE_ARRAY_LENGTH {
            let object = self.allocate_young(<TaggedArrayBase<FixedArray, Object>>::size_for(length as i32));
            object.set_map_after_allocation(
                self.isolate,
                Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(self.isolate).fixed_array_map()),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
            let array = unchecked_cast_heap_object::<Tagged<FixedArray>>(object);
            array.set_length(length);
            handle::<_, Handle_2<FixedArray>>(array, self.isolate)
        } else {
            self.factory().new_fixed_array(length, AllocationType::Young, AllocationHint::new())
        };
        let no_gc = DisallowGarbageCollection::new();
        let array = result.deref();
        rt::object!(WriteBarrierModeScope, mut mode = array.get_write_barrier_mode(no_gc));
        for i in 0..length {
            array.set_value(i, TaggedObject::from_tagged_impl(element.call(i).base), mode.deref());
        }
        result
    }

    #[inline(always)]
    pub unsafe fn new_js_array(
        &self,
        elements: DirectHandle<FixedArrayBase>,
        kind: ElementsKind,
        length: u32,
    ) -> Handle_2<JSArray> {
        let object = self.allocate_young(size_of::<JSArray>() as i32);
        let map = self.isolate.raw_native_context().get_initial_js_array_map(kind);
        // DCHECK_EQ(map->instance_size(), sizeof(JSArray));
        object.set_map_after_allocation(self.isolate, map, WriteBarrierMode::SKIP_WRITE_BARRIER);
        let array = unchecked_cast_heap_object::<Tagged<JSArray>>(object);
        array.set_raw_properties_or_hash(
            TaggedUnionSwissNameDictionary::from_tagged_read_only(
                ReadOnlyRoots::from_isolate(self.isolate).empty_fixed_array(),
            ),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        array.set_elements(elements.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        array.set_length(Smi::from_uint(length));
        handle(array, self.isolate)
    }

    #[inline(always)]
    pub unsafe fn new_raw_one_byte_string(&self, length: u32) -> Handle_2<SeqOneByteString> {
        // DCHECK_LT(0, length);
        // DCHECK_GE(String::MAX_LENGTH, length);
        let object = self.allocate_young(SeqOneByteString::size_for(length as i32));
        object.set_map_after_allocation(
            self.isolate,
            Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(self.isolate).seq_one_byte_string_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let string = unchecked_cast_heap_object::<Tagged<SeqOneByteString>>(object);
        string.clear_padding_destructively(length);
        string.set_length(length);
        string.set_raw_hash_field(Name::EMPTY_HASH_FIELD as u32);
        handle(string, self.isolate)
    }

    /// Creates an object with exactly this map. Returns null if the properties
    /// don't fit to it.
    pub unsafe fn try_build_json_object(
        &self,
        cont: Ptr<JsonContinuation<Char>>,
        map: DirectHandle<Map>,
    ) -> Tagged<JSObject> {
        // If parse_json_object_properties<FastIterableState::JsonFast> matched all
        // property keys against the map in exact sequence without any trailing
        // properties (fast_keys_matched == true) and the object contains no indexed
        // array elements (cont.elements == 0), we can bypass JSDataObjectBuilder
        // entirely.
        //
        // Note:
        // 1. If the map was deprecated, we must skip the fast path because
        //    fast_keys_matched was verified against the old map and the updated map
        //    may have a different descriptor layout or be a dictionary map.
        // 2. IsFastElementsKind(map->elements_kind()) is required because we
        //    initialize object->set_elements(empty_fixed_array()). An empty fixed
        //    array is a valid backing store for any fast elements kind when element
        //    capacity is 0, but is invalid for dictionary elements maps.
        if !cont.fast_keys_matched
            || cont.elements > 0
            || map.is_null()
            || map.is_deprecated()
            || !is_fast_elements_kind(map.elements_kind())
        {
            return Tagged::new();
        }
        // fast_keys_matched guarantees exact descriptor count alignment. How much is
        // read from the property stack must not depend on the map, which is in the
        // sandbox.
        let length = self.property_stack.size().wrapping_sub(cont.index()) as i32;
        // DCHECK_EQ(length, map->number_of_own_descriptors());
        // DCHECK_LE(length, map->get_in_object_properties());
        // DCHECK(!map->is_inobject_slack_tracking_in_progress());
        let properties = self.property_stack.begin_mut().add(cont.index());
        // Verify that every parsed property value satisfies the representation and
        // field type expected by the map's descriptors.
        let mut new_heap_numbers: u32 = 0;
        let descriptors = map.instance_descriptors();
        for i in 0..length {
            let descriptor = InternalIndex::new(i as usize);
            let details = descriptors.get_details(descriptor);
            // Fast iterable keys (JsonFast) are guaranteed to be in-object data
            // fields.
            // DCHECK_EQ(details.kind(), PropertyKind::Data);
            // DCHECK_EQ(details.location(), PropertyLocation::kField);
            let representation = details.representation();
            let value = properties.offset(i as isize).value.deref_object();
            // DCHECK(!representation.is_none());
            if representation.is_tagged() {
                continue;
            }
            if is_smi_object(value) {
                if representation.is_smi() {
                    continue;
                }
                if !representation.is_double() {
                    return Tagged::new();
                }
                new_heap_numbers = new_heap_numbers.wrapping_add(1);
            } else if representation.is_heap_object() {
                if descriptors.get_value(descriptor).ne_strong(FieldType::any().base.base)
                    && !FieldType::now_contains_tagged(descriptors.get_field_type(descriptor), value)
                {
                    return Tagged::new();
                }
            } else if !representation.is_double() || !is_heap_number(value) {
                return Tagged::new();
            }
        }
        // Create a folded mutable HeapNumber allocation area before allocating
        // the object -- this ensures that there is no allocation between the
        // object allocation and its initial fields being initialized, where the
        // verifier would see invalid double field state.
        let mut heap_numbers = FoldedMutableHeapNumberAllocation::new(self.isolate, new_heap_numbers);
        let raw_object = self.allocate_young(map.instance_size());
        let no_gc = DisallowGarbageCollection::new();
        raw_object.set_map_after_allocation(self.isolate, map.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        let object = cast::<JSObject, HeapObject, _, Tagged<JSObject>>(raw_object);
        let roots = ReadOnlyRoots::from_isolate(self.isolate);
        object.set_raw_properties_or_hash(
            TaggedUnionSwissNameDictionary::from_tagged_read_only(roots.empty_fixed_array()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        object.set_elements(
            <Tagged<FixedArrayBase>>::from_tagged_fixed_array(roots.empty_fixed_array()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let mut offset = map.get_in_object_property_offset(0);
        let add_field = {
            let offset = offset.p();
            move |value: TaggedObject| {
                object.raw_fast_inobject_property_at_put(
                    FieldIndex::for_in_object_offset(*offset, FieldIndexEncoding::Tagged),
                    value,
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
                *offset.m() = (*offset).wrapping_add(TAGGED_SIZE);
            }
        };
        if new_heap_numbers == 0 {
            for i in 0..length {
                add_field(properties.offset(i as isize).value.deref_object());
            }
        } else {
            let descriptors = map.instance_descriptors();
            rt::scoped!(
                FoldedMutableHeapNumberAllocator,
                allocator = FoldedMutableHeapNumberAllocator::new(self.isolate, heap_numbers.p(), no_gc)
            );
            for i in 0..length {
                let value = properties.offset(i as isize).value.deref_object();
                if descriptors.get_details(InternalIndex::new(i as usize)).representation().is_double()
                    && is_smi_object(value)
                {
                    value.assign(
                        allocator.allocate(Float64::from_maybe_nan(Object::number_value_object(value))).base.base,
                    );
                }
                add_field(value);
            }
        }
        while offset < map.instance_size() {
            add_field(TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base));
        }
        object
    }

    pub unsafe fn try_build_json_object_should_track_json_source(
        &self,
        cont: Ptr<JsonContinuation<Char>>,
        map: DirectHandle<Map>,
    ) -> Tagged<JSObject> {
        // If parse_json_object_properties<FastIterableState::JsonFast> matched all
        // property keys against the map in exact sequence without any trailing
        // properties (fast_keys_matched == true) and the object contains no indexed
        // array elements (cont.elements == 0), we can bypass JSDataObjectBuilder
        // entirely.
        //
        // Note:
        // 1. If the map was deprecated, we must skip the fast path because
        //    fast_keys_matched was verified against the old map and the updated map
        //    may have a different descriptor layout or be a dictionary map.
        // 2. IsFastElementsKind(map->elements_kind()) is required because we
        //    initialize object->set_elements(empty_fixed_array()). An empty fixed
        //    array is a valid backing store for any fast elements kind when element
        //    capacity is 0, but is invalid for dictionary elements maps.
        if !cont.fast_keys_matched
            || cont.elements > 0
            || map.is_null()
            || map.is_deprecated()
            || !is_fast_elements_kind(map.elements_kind())
        {
            return Tagged::new();
        }
        // fast_keys_matched guarantees exact descriptor count alignment. How much is
        // read from the property stack must not depend on the map, which is in the
        // sandbox.
        let length = self.property_stack.size().wrapping_sub(cont.index()) as i32;
        // DCHECK_EQ(length, map->number_of_own_descriptors());
        // DCHECK_LE(length, map->get_in_object_properties());
        // DCHECK(!map->is_inobject_slack_tracking_in_progress());
        let properties = self.property_stack.begin_mut().add(cont.index());
        // Verify that every parsed property value satisfies the representation and
        // field type expected by the map's descriptors.
        let mut new_heap_numbers: u32 = 0;
        let descriptors = map.instance_descriptors();
        for i in 0..length {
            let descriptor = InternalIndex::new(i as usize);
            let details = descriptors.get_details(descriptor);
            // Fast iterable keys (JsonFast) are guaranteed to be in-object data
            // fields.
            // DCHECK_EQ(details.kind(), PropertyKind::Data);
            // DCHECK_EQ(details.location(), PropertyLocation::kField);
            let representation = details.representation();
            let value = properties.offset(i as isize).value.deref_object();
            // DCHECK(!representation.is_none());
            if representation.is_tagged() {
                continue;
            }
            if is_smi_object(value) {
                if representation.is_smi() {
                    continue;
                }
                if !representation.is_double() {
                    return Tagged::new();
                }
                new_heap_numbers = new_heap_numbers.wrapping_add(1);
            } else if representation.is_heap_object() {
                if descriptors.get_value(descriptor).ne_strong(FieldType::any().base.base)
                    && !FieldType::now_contains_tagged(descriptors.get_field_type(descriptor), value)
                {
                    return Tagged::new();
                }
            } else {
                if !representation.is_double() || !is_heap_number(value) {
                    return Tagged::new();
                }
                new_heap_numbers = new_heap_numbers.wrapping_add(1);
            }
        }
        // Create a folded mutable HeapNumber allocation area before allocating
        // the object -- this ensures that there is no allocation between the
        // object allocation and its initial fields being initialized, where the
        // verifier would see invalid double field state.
        let mut heap_numbers = FoldedMutableHeapNumberAllocation::new(self.isolate, new_heap_numbers);
        let raw_object = self.allocate_young(map.instance_size());
        let no_gc = DisallowGarbageCollection::new();
        raw_object.set_map_after_allocation(self.isolate, map.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER);
        let object = cast::<JSObject, HeapObject, _, Tagged<JSObject>>(raw_object);
        let roots = ReadOnlyRoots::from_isolate(self.isolate);
        object.set_raw_properties_or_hash(
            TaggedUnionSwissNameDictionary::from_tagged_read_only(roots.empty_fixed_array()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        object.set_elements(
            <Tagged<FixedArrayBase>>::from_tagged_fixed_array(roots.empty_fixed_array()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let mut offset = map.get_in_object_property_offset(0);
        let add_field = {
            let offset = offset.p();
            move |value: TaggedObject| {
                object.raw_fast_inobject_property_at_put(
                    FieldIndex::for_in_object_offset(*offset, FieldIndexEncoding::Tagged),
                    value,
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
                *offset.m() = (*offset).wrapping_add(TAGGED_SIZE);
            }
        };
        if new_heap_numbers == 0 {
            for i in 0..length {
                add_field(properties.offset(i as isize).value.deref_object());
            }
        } else {
            let descriptors = map.instance_descriptors();
            rt::scoped!(
                FoldedMutableHeapNumberAllocator,
                allocator = FoldedMutableHeapNumberAllocator::new(self.isolate, heap_numbers.p(), no_gc)
            );
            for i in 0..length {
                let value = properties.offset(i as isize).value.deref_object();
                if descriptors.get_details(InternalIndex::new(i as usize)).representation().is_double() {
                    value.assign(
                        allocator.allocate(Float64::from_maybe_nan(Object::number_value_object(value))).base.base,
                    );
                }
                add_field(value);
            }
        }
        while offset < map.instance_size() {
            add_field(TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base));
        }
        object
    }

    pub unsafe fn build_json_object<const N: u32>(
        &self,
        cont: Ptr<JsonContinuation<Char>>,
        mut feedback: DirectHandle<Map>,
    ) -> Handle_2<JSObject>
    where
        Ptr<u8>: CompareCharsEqual<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
        Self: MakeString,
    {
        if !feedback.is_null() && feedback.is_deprecated() {
            feedback = Map::update(self.isolate, feedback);
        }
        let start = cont.index();
        // DCHECK_LE(start, property_stack.size());
        let length = self.property_stack.size().wrapping_sub(start) as i32;
        let named_length = length.wrapping_sub(cont.elements as i32);
        // DCHECK_LE(0, named_length);
        let mut elements_kind = ElementsKind::HOLEY_ELEMENTS;
        // First store the elements.
        let elements: Handle_2<FixedArrayBase> = if cont.elements > 0 {
            // Store as dictionary elements if that would use less memory.
            if should_convert_to_slow_elements(cont.elements, cont.max_index.wrapping_add(1)) {
                let elms = HashTable::<NumberDictionary, NumberDictionaryShape>::make(
                    self.isolate,
                    cont.elements,
                    AllocationType::Young,
                    MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                );
                for i in 0..length {
                    let property = self.property_stack.index_mut(start.wrapping_add(i as usize));
                    if !property.string.is_index() {
                        continue;
                    }
                    let index = property.string.index();
                    let value = DirectHandle::<Object, Handle<Object>>::from_handle(property.value);
                    NumberDictionary::unchecked_set(self.isolate, DirectHandle::from_handle(elms), index, value);
                }
                elms.set_initial_number_of_elements(cont.elements as i32);
                elms.update_max_number_key(cont.max_index, DirectHandle::from_handle(Handle_2::<JSObject>::null()));
                elements_kind = ElementsKind::DICTIONARY_ELEMENTS;
                Handle_2::<FixedArrayBase>::from_handle(elms)
            } else {
                let elms =
                    self.factory().new_fixed_array_with_holes(cont.max_index.wrapping_add(1), AllocationType::Young);
                let raw_elements = elms.deref();
                for i in 0..length {
                    let property = self.property_stack.index_mut(start.wrapping_add(i as usize));
                    if !property.string.is_index() {
                        continue;
                    }
                    let index = property.string.index();
                    let value = DirectHandle::<Object, Handle<Object>>::from_handle(property.value);
                    // FixedArray is the most recent young allocation, so no write barrier
                    // required.
                    raw_elements.set_value(index, value.deref_object(), WriteBarrierMode::SKIP_WRITE_BARRIER);
                }
                Handle_2::<FixedArrayBase>::from_handle(elms)
            }
        } else {
            Handle_2::<FixedArrayBase>::from_handle(self.factory().empty_fixed_array())
        };
        // When tracking JSON source with a reviver, do not use mutable HeapNumbers.
        // In this mode, values are snapshotted at the beginning because the source is
        // only passed to the reviver if the reviver does not muck with the original
        // value. Mutable HeapNumbers would make the snapshot incorrect.
        rt::local!(
            js_data_object_builder = JSDataObjectBuilder::construct(
                self.isolate,
                elements_kind,
                named_length,
                feedback,
                HeapNumberMode::from_raw(N)
            )
        );
        let mut it = NamedPropertyIterator::new(
            self.p(),
            self.property_stack.begin_mut().add(start),
            self.property_stack.end_mut(),
        );
        js_data_object_builder
            .build_from_iterator::<Char>(it.p(), MaybeDirectHandle::from_handle::<FixedArrayBase, _>(elements))
    }

    pub unsafe fn build_json_array(&self, start: usize) -> Handle<Object> {
        let length = self.element_stack.size().wrapping_sub(start) as u32;
        let mut kind = ElementsKind::PACKED_SMI_ELEMENTS;
        {
            let mut i = start;
            while i < self.element_stack.size() {
                let value = (*self.element_stack.index_mut(i)).deref_object();
                if is_heap_object(value) {
                    if is_heap_number_heap_object(cast::<HeapObject, Object, _, _>(value)) {
                        kind = ElementsKind::PACKED_DOUBLE_ELEMENTS;
                    } else {
                        kind = ElementsKind::PACKED_ELEMENTS;
                        break;
                    }
                }
                i += 1;
            }
        }
        rt::scoped!(HandleScope, inner_scope = HandleScope::new(self.isolate()));
        let elements: Handle_2<FixedArrayBase> = if matches!(kind, ElementsKind::PACKED_DOUBLE_ELEMENTS) {
            FixedDoubleArray::make_isolate_2(
                self.isolate(),
                length,
                move |i: u32| {
                    Object::number_value_object(
                        (*self.element_stack.index_mut(start.wrapping_add(i as usize))).deref_object(),
                    )
                },
                AllocationType::Young,
            )
        } else {
            Handle_2::<FixedArrayBase>::from_handle(
                self.new_fixed_array(length, Ptr::to(&mut BuildJsonArrayClosure::<Char> { this_: self.p(), start })),
            )
        };
        Handle::from_handle(inner_scope.close_and_escape(self.new_js_array(
            DirectHandle::from_handle(elements),
            kind,
            length,
        )))
    }

    /// Parse rawJSON value.
    pub unsafe fn parse_raw_json(&self) -> bool
    where
        Char: GetTokenForCharacter,
        Self: ScanJsonString
            + ParseJsonNumberAsDoubleOrSmi
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + CurrentCharacter,
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
    {
        if self.is_at_end() {
            self.isolate.throw(
                TaggedObject::from_tagged_impl(
                    self.isolate.factory().new_syntax_error(MessageTemplate::InvalidRawJsonValue).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return false;
        }
        self.m().next = <Char as GetTokenForCharacter>::get_token_for_character(*self.cursor);
        match self.peek() {
            JsonToken::STRING => {
                self.consume(JsonToken::STRING);
                <Self as ScanJsonString>::scan_json_string(self, false, 0);
            }
            JsonToken::NUMBER => {
                self.parse_json_number();
            }
            JsonToken::TRUE_LITERAL => {
                self.scan_literal::<5>(Ptr::new(rt::literal(b"true\0")));
            }
            JsonToken::FALSE_LITERAL => {
                self.scan_literal::<6>(Ptr::new(rt::literal(b"false\0")));
            }
            JsonToken::NULL_LITERAL => {
                self.scan_literal::<5>(Ptr::new(rt::literal(b"null\0")));
            }
            _ => {
                self.report_unexpected_character(<Self as CurrentCharacter>::current_character(self));
                return false;
            }
        }
        if self.isolate.has_exception() {
            return false;
        }
        if self.cursor != self.end {
            self.isolate.throw(
                TaggedObject::from_tagged_impl(
                    self.isolate.factory().new_syntax_error(MessageTemplate::InvalidRawJsonValue).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return false;
        }
        true
    }

    /// {place} is a hash of where the value is: of the key it belongs to, or that
    /// the array around it belongs to.
    #[inline(always)]
    pub unsafe fn parse_json_value_recursive_parse_json_property_value_closure<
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
        &self,
        place: Ptr<ParseJsonPropertyValueClosure<Char>>,
        feedback: Handle_2<Map>,
    ) -> MaybeHandle<Object>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Char: Invoke<Char, Ptr<Char>> + GetTokenForCharacter,
        Self: ParseJsonNumberAsDoubleOrSmi
            + ParseFastJsonString<Char>
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + PlaceOf
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + CurrentCharacter
            + MakeString
            + ScanJsonString
            + IsNextToken<Char, { JsonToken::RBRACE as u8 }, N, M>
            + SkipWhitespace<Char>
            + ScanJsonPropertyKey<Char>
            + IsNextToken<Char, { JsonToken::COLON as u8 }, K, L>
            + IsNextToken<Char, { JsonToken::RBRACK as u8 }, N2, N2_2>
            + IsNextToken<Char, { JsonToken::COMMA as u8 }, N2_3, N2_4>
            + IsNextToken<Char, { JsonToken::STRING as u8 }, N2_5, N2_6>
            + HashObjectStart
            + FastQuotedKeyMatch<Char>
            + FastKeyMatch<Char>
            + ParseFastJsonPropertyValue<Char>,
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        JsonContinuation<Char>: Type,
        Ptr<u8>: CompareCharsEqual<Char> + CompareCharsEqualUnsigned<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        self.get_next_non_whitespace_token();
        match self.peek() {
            JsonToken::NUMBER => MaybeHandle::from_handle_2(self.parse_json_number()),
            JsonToken::STRING => {
                rt::scoped!(LocalCursor<Char>, cursor = LocalCursor::new(self.cursor.p()));
                <Self as ParseFastJsonString<Char>>::parse_fast_json_string(self, cursor.p())
            }
            JsonToken::TRUE_LITERAL => {
                self.scan_literal::<5>(Ptr::new(rt::literal(b"true\0")));
                MaybeHandle::<Object>::from_handle(self.factory().true_value())
            }
            JsonToken::FALSE_LITERAL => {
                self.scan_literal::<6>(Ptr::new(rt::literal(b"false\0")));
                MaybeHandle::<Object>::from_handle(self.factory().false_value())
            }
            JsonToken::NULL_LITERAL => {
                self.scan_literal::<5>(Ptr::new(rt::literal(b"null\0")));
                MaybeHandle::<Object>::from_handle(self.factory().null_value())
            }
            JsonToken::LBRACE => {
                self.parse_json_object::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(place.call(), feedback)
            }
            JsonToken::LBRACK => self.parse_json_array::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(place.call()),
            JsonToken::COLON
            | JsonToken::COMMA
            | JsonToken::ILLEGAL
            | JsonToken::RBRACE
            | JsonToken::RBRACK
            | JsonToken::EOS => {
                self.report_unexpected_character(<Self as CurrentCharacter>::current_character(self));
                // Pop the continuation stack to correctly tear down handle scopes.
                MaybeHandle::<Object>::new()
            }
            JsonToken::WHITESPACE => unreachable!(),
        }
    }

    #[inline(always)]
    pub unsafe fn parse_json_value_recursive<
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
        &self,
        place: Ptr<JsonParserParseJsonArrayClosure_2<Char>>,
        feedback: Handle_2<Map>,
    ) -> MaybeHandle<Object>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Char: Invoke<Char, Ptr<Char>> + GetTokenForCharacter,
        Self: ParseJsonNumberAsDoubleOrSmi
            + ParseFastJsonString<Char>
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + MakeString
            + ScanJsonString
            + IsNextToken<Char, { JsonToken::RBRACE as u8 }, N, M>
            + SkipWhitespace<Char>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + ScanJsonPropertyKey<Char>
            + IsNextToken<Char, { JsonToken::COLON as u8 }, K, L>
            + IsNextToken<Char, { JsonToken::RBRACK as u8 }, N2, N2_2>
            + CurrentCharacter
            + IsNextToken<Char, { JsonToken::COMMA as u8 }, N2_3, N2_4>
            + IsNextToken<Char, { JsonToken::STRING as u8 }, N2_5, N2_6>
            + HashObjectStart
            + PlaceOf
            + FastQuotedKeyMatch<Char>
            + FastKeyMatch<Char>
            + ParseFastJsonPropertyValue<Char>,
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        JsonContinuation<Char>: Type,
        Ptr<u8>: CompareCharsEqual<Char> + CompareCharsEqualUnsigned<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        self.get_next_non_whitespace_token();
        match self.peek() {
            JsonToken::NUMBER => MaybeHandle::from_handle_2(self.parse_json_number()),
            JsonToken::STRING => {
                rt::scoped!(LocalCursor<Char>, cursor = LocalCursor::new(self.cursor.p()));
                <Self as ParseFastJsonString<Char>>::parse_fast_json_string(self, cursor.p())
            }
            JsonToken::TRUE_LITERAL => {
                self.scan_literal::<5>(Ptr::new(rt::literal(b"true\0")));
                MaybeHandle::<Object>::from_handle(self.factory().true_value())
            }
            JsonToken::FALSE_LITERAL => {
                self.scan_literal::<6>(Ptr::new(rt::literal(b"false\0")));
                MaybeHandle::<Object>::from_handle(self.factory().false_value())
            }
            JsonToken::NULL_LITERAL => {
                self.scan_literal::<5>(Ptr::new(rt::literal(b"null\0")));
                MaybeHandle::<Object>::from_handle(self.factory().null_value())
            }
            JsonToken::LBRACE => {
                self.parse_json_object::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(place.call(), feedback)
            }
            JsonToken::LBRACK => self.parse_json_array::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(place.call()),
            JsonToken::COLON
            | JsonToken::COMMA
            | JsonToken::ILLEGAL
            | JsonToken::RBRACE
            | JsonToken::RBRACK
            | JsonToken::EOS => {
                self.report_unexpected_character(<Self as CurrentCharacter>::current_character(self));
                // Pop the continuation stack to correctly tear down handle scopes.
                MaybeHandle::<Object>::new()
            }
            JsonToken::WHITESPACE => unreachable!(),
        }
    }

    #[inline(always)]
    pub unsafe fn parse_json_value_recursive_parse_json_closure<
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
        &self,
        place: Ptr<ParseJsonClosure<Char>>,
        feedback: Handle_2<Map>,
    ) -> MaybeHandle<Object>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Char: Invoke<Char, Ptr<Char>> + GetTokenForCharacter,
        Self: ParseJsonNumberAsDoubleOrSmi
            + ParseFastJsonString<Char>
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + MakeString
            + ScanJsonString
            + IsNextToken<Char, { JsonToken::RBRACE as u8 }, N, M>
            + SkipWhitespace<Char>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + ScanJsonPropertyKey<Char>
            + IsNextToken<Char, { JsonToken::COLON as u8 }, K, L>
            + IsNextToken<Char, { JsonToken::RBRACK as u8 }, N2, N2_2>
            + CurrentCharacter
            + IsNextToken<Char, { JsonToken::COMMA as u8 }, N2_3, N2_4>
            + IsNextToken<Char, { JsonToken::STRING as u8 }, N2_5, N2_6>
            + HashObjectStart
            + PlaceOf
            + FastQuotedKeyMatch<Char>
            + FastKeyMatch<Char>
            + ParseFastJsonPropertyValue<Char>,
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        JsonContinuation<Char>: Type,
        Ptr<u8>: CompareCharsEqual<Char> + CompareCharsEqualUnsigned<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        self.get_next_non_whitespace_token();
        match self.peek() {
            JsonToken::NUMBER => MaybeHandle::from_handle_2(self.parse_json_number()),
            JsonToken::STRING => {
                rt::scoped!(LocalCursor<Char>, cursor = LocalCursor::new(self.cursor.p()));
                <Self as ParseFastJsonString<Char>>::parse_fast_json_string(self, cursor.p())
            }
            JsonToken::TRUE_LITERAL => {
                self.scan_literal::<5>(Ptr::new(rt::literal(b"true\0")));
                MaybeHandle::<Object>::from_handle(self.factory().true_value())
            }
            JsonToken::FALSE_LITERAL => {
                self.scan_literal::<6>(Ptr::new(rt::literal(b"false\0")));
                MaybeHandle::<Object>::from_handle(self.factory().false_value())
            }
            JsonToken::NULL_LITERAL => {
                self.scan_literal::<5>(Ptr::new(rt::literal(b"null\0")));
                MaybeHandle::<Object>::from_handle(self.factory().null_value())
            }
            JsonToken::LBRACE => {
                self.parse_json_object::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(place.call() as u32, feedback)
            }
            JsonToken::LBRACK => {
                self.parse_json_array::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(place.call() as u32)
            }
            JsonToken::COLON
            | JsonToken::COMMA
            | JsonToken::ILLEGAL
            | JsonToken::RBRACE
            | JsonToken::RBRACK
            | JsonToken::EOS => {
                self.report_unexpected_character(<Self as CurrentCharacter>::current_character(self));
                // Pop the continuation stack to correctly tear down handle scopes.
                MaybeHandle::<Object>::new()
            }
            JsonToken::WHITESPACE => unreachable!(),
        }
    }

    #[inline(always)]
    pub unsafe fn check_with_cursor<const TOKEN: u8, const N: u8, const M: u16>(
        &self,
        cursor: Ptr<LocalCursor<Char>>,
    ) -> bool
    where
        Self: IsNextToken<Char, TOKEN, N, M> + SkipWhitespace<Char>,
        Char: GetTokenForCharacter,
    {
        if <Self as IsNextToken<Char, TOKEN, N, M>>::is_next_token(self, *cursor.to_ptr_ref()) {
            cursor.inc();
            return true;
        }
        <Self as SkipWhitespace<Char>>::skip_whitespace(self, cursor);
        if <Self as IsNextToken<Char, TOKEN, N, M>>::is_next_token(self, *cursor.to_ptr_ref()) {
            cursor.inc();
            return true;
        }
        self.m().next = if *cursor.to_ptr_ref() < self.end {
            <Char as GetTokenForCharacter>::get_token_for_character((*cursor).deref())
        } else {
            JsonToken::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn check_with_cursor_eos(&self, cursor: Ptr<LocalCursor<Char>>) -> bool
    where
        Self: SkipWhitespace<Char>,
        Char: GetTokenForCharacter,
    {
        if self.is_next_token_eos(*cursor.to_ptr_ref()) {
            return true;
        }
        <Self as SkipWhitespace<Char>>::skip_whitespace(self, cursor);
        if self.is_next_token_eos(*cursor.to_ptr_ref()) {
            return true;
        }
        self.m().next = if *cursor.to_ptr_ref() < self.end {
            <Char as GetTokenForCharacter>::get_token_for_character((*cursor).deref())
        } else {
            JsonToken::EOS
        };
        false
    }

    #[inline(always)]
    pub unsafe fn expect_next_local_cursor<const TOKEN: u8, const N: u8, const M: u16>(
        &self,
        cursor: Ptr<LocalCursor<Char>>,
        error_message: optional_2<MessageTemplate>,
    ) -> bool
    where
        Self: Check<Char, TOKEN, N, M> + GetErrorMessageWithEllipses + CalculateFileLocation,
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
    {
        if <Self as Check<Char, TOKEN, N, M>>::check(self, cursor) {
            return true;
        }
        cursor.release();
        self.report_unexpected_token(self.peek(), error_message);
        false
    }

    #[inline(always)]
    pub unsafe fn fast_key_match_json_string(
        &self,
        key_chars: Ptr<u8>,
        key_length: u32,
        scanned_key: JsonString,
    ) -> bool
    where
        Ptr<u8>: CompareCharsEqualUnsigned<Char>,
    {
        key_length == scanned_key.length()
            && compare_chars_equal(key_chars, self.chars.offset(scanned_key.start() as isize), key_length as usize)
    }

    #[inline(always)]
    pub unsafe fn parse_json_property_value<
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
        &self,
        key: Ptr<JsonString>,
    ) -> bool
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Self: IsNextToken<Char, { JsonToken::COLON as u8 }, N, M>
            + SkipWhitespace<Char>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + ParseJsonNumberAsDoubleOrSmi
            + ParseFastJsonString<Char>
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + PlaceOf
            + CurrentCharacter
            + MakeString
            + ScanJsonString
            + IsNextToken<Char, { JsonToken::RBRACE as u8 }, K, L>
            + ScanJsonPropertyKey<Char>
            + IsNextToken<Char, { JsonToken::RBRACK as u8 }, N2, N2_2>
            + IsNextToken<Char, { JsonToken::COMMA as u8 }, N2_3, N2_4>
            + IsNextToken<Char, { JsonToken::STRING as u8 }, N2_5, N2_6>
            + HashObjectStart
            + FastQuotedKeyMatch<Char>
            + FastKeyMatch<Char>
            + ParseFastJsonPropertyValue<Char>,
        Char: GetTokenForCharacter + Invoke<Char, Ptr<Char>>,
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        JsonContinuation<Char>: Type,
        Ptr<u8>: CompareCharsEqual<Char> + CompareCharsEqualUnsigned<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        if !self.expect_next::<{ JsonToken::COLON as u8 }, N, M>(optional_2::from_value(
            MessageTemplate::JsonParseExpectedColonAfterPropertyName,
        )) {
            return false;
        }
        let mut value = Handle::<Object>::new();
        if !self.parse_json_value_recursive_parse_json_property_value_closure::<K, L, N, M, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(Ptr::to(&mut ParseJsonPropertyValueClosure::<Char> { this_: self.p(), key }), Handle_2::new()).to_handle_2(value.p()) {
            return false;
        }
        self.property_stack.emplace_back_3::<Ptr<Handle<Object>>, _, _>(key, value.p());
        true
    }

    /// General number parser when an inline Smi scan in
    /// `ParseFastJsonPropertyValue` encounters a decimal point, exponent, or >9
    /// digits starting at `start`.
    pub unsafe fn parse_general_json_number(&self, start: Ptr<Char>) -> MaybeHandle<Object>
    where
        Self: ParseGeneralJsonNumberAsDoubleOrSmi<Char>,
    {
        let mut double_number = 0.0f64;
        let mut smi_number: i32 = 0;
        if <Self as ParseGeneralJsonNumberAsDoubleOrSmi<Char>>::parse_general_json_number_as_double_or_smi(
            self,
            double_number.p(),
            smi_number.p(),
            start,
        ) {
            return MaybeHandle::from_handle(self.factory().new_heap_number_young(double_number));
        }
        if self.isolate.has_exception() {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle_smi(handle(Smi::from_int(smi_number), self.isolate))
    }

    #[inline(always)]
    pub unsafe fn parse_fast_json_object_properties<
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
        &self,
        cont: Ptr<JsonContinuation<Char>>,
        mut first_token_msg: MessageTemplate,
        descriptors: Handle_2<DescriptorArray>,
        nof_descriptors: u16,
    ) -> bool
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Self: FastQuotedKeyMatch<Char>
            + IsNextToken<Char, { JsonToken::STRING as u8 }, N, M>
            + SkipWhitespace<Char>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + FastKeyMatch<Char>
            + IsNextToken<Char, { JsonToken::COLON as u8 }, K, L>
            + ParseFastJsonPropertyValue<Char>
            + ScanJsonPropertyKey<Char>
            + ParseJsonNumberAsDoubleOrSmi
            + ParseFastJsonString<Char>
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + PlaceOf
            + CurrentCharacter
            + IsNextToken<Char, { JsonToken::COMMA as u8 }, N2, N2_2>
            + MakeString
            + ScanJsonString
            + IsNextToken<Char, { JsonToken::RBRACE as u8 }, N2_3, N2_4>
            + IsNextToken<Char, { JsonToken::RBRACK as u8 }, N2_5, N2_6>
            + HashObjectStart,
        Char: GetTokenForCharacter + Invoke<Char, Ptr<Char>>,
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        JsonContinuation<Char>: Type,
        Ptr<u8>: CompareCharsEqual<Char> + CompareCharsEqualUnsigned<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        // DCHECK_GT(nof_descriptors, 0);
        let idx = InternalIndex::new(0);
        let descriptors_end = InternalIndex::new(nof_descriptors as usize);
        rt::scoped!(LocalCursor<Char>, cursor = LocalCursor::new(self.cursor.p()));
        loop {
            let mut key_start: u32 = 0;
            let no_gc = DisallowGarbageCollection::new();
            // DCHECK_LT(idx, descriptors_end);
            let expected_key = cast::<String, Name, _, Tagged<String>>(descriptors.get_key(idx));
            // Fast iterable keys are guaranteed to be 1-byte.
            let expected_chars = get_fast_key_chars(self.isolate, expected_key, expected_key.map(), no_gc);
            let key_length = expected_key.length();
            let mut key_match = <Self as FastQuotedKeyMatch<Char>>::fast_quoted_key_match(
                self,
                expected_chars,
                key_length as usize,
                *cursor.to_ptr_ref(),
            );
            if key_match {
                key_start = rt::ptr_diff((*cursor.to_ptr_ref()).add(1), self.chars) as u32;
                cursor.add_assign(key_length.wrapping_add(3) as isize);
            } else {
                if !self.expect_next_local_cursor::<{ JsonToken::STRING as u8 }, N, M>(
                    cursor.p(),
                    optional_2::from_value_2(first_token_msg),
                ) {
                    return false;
                }
                let no_gc = DisallowGarbageCollection::new();
                let expected_key = cast::<String, Name, _, Tagged<String>>(descriptors.get_key(idx));
                let expected_chars = get_fast_key_chars(self.isolate, expected_key, expected_key.map(), no_gc);
                key_match = <Self as FastKeyMatch<Char>>::fast_key_match(
                    self,
                    expected_chars,
                    key_length,
                    *cursor.to_ptr_ref(),
                );
                if key_match {
                    key_start = rt::ptr_diff(*cursor.to_ptr_ref(), self.chars) as u32;
                    cursor.add_assign(key_length as isize);
                    // Consume the closing double quote.
                    // DCHECK_EQ(*cursor, '"');
                    cursor.inc();
                    if !self.expect_next_local_cursor::<{ JsonToken::COLON as u8 }, K, L>(
                        cursor.p(),
                        optional_2::from_value(MessageTemplate::JsonParseExpectedColonAfterPropertyName),
                    ) {
                        return false;
                    }
                }
            }
            first_token_msg = MessageTemplate::JsonParseExpectedDoubleQuotedPropertyName;
            if key_match {
                let key = JsonString::with_start(
                    key_start,
                    key_length,
                    /* needs_conversion = */ size_of::<Char>() == 2,
                    /* internalize = */ true,
                    /* has_escape = */ false,
                );
                idx.inc();
                if !<Self as ParseFastJsonPropertyValue<Char>>::parse_fast_json_property_value(
                    self,
                    cursor.p(),
                    key.p(),
                ) {
                    return false;
                }
            } else {
                rt::object!(SuspendScope<Char>, mut suspend = cursor.suspend());
                let key = <Self as ScanJsonPropertyKey<Char>>::scan_json_property_key(self, cont);
                if !key.is_index() {
                    // Feedback doesn't match. Finish processing the current property and
                    // continue in slow-path if we have more properties.
                    if !self.parse_json_property_value::<K, L, N2_3, N2_4, N2_5, N2_6, N2, N2_2, N, M>(key.p()) {
                        return false;
                    }
                    if self.check::<{ JsonToken::COMMA as u8 }, N2, N2_2>() {
                        return self.parse_slow_json_object_properties::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(
                            cont,
                            first_token_msg,
                        );
                    }
                    return true;
                }
                if !self.parse_json_property_value::<K, L, N2_3, N2_4, N2_5, N2_6, N2, N2_2, N, M>(key.p()) {
                    return false;
                }
            }
            if !self.check_with_cursor::<{ JsonToken::COMMA as u8 }, N2, N2_2>(cursor.p()) {
                break;
            }
            if idx.eq(descriptors_end) {
                // Additional, unknown properties. Scan them slow.
                cursor.release();
                return self.parse_slow_json_object_properties::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(
                    cont,
                    first_token_msg,
                );
            }
        }
        if matches!(self.next, JsonToken::RBRACE) && idx.eq(descriptors_end) {
            cont.m().fast_keys_matched = true;
        }
        true
    }

    #[inline(always)]
    pub unsafe fn parse_slow_json_object_properties<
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
        &self,
        cont: Ptr<JsonContinuation<Char>>,
        mut first_token_msg: MessageTemplate,
    ) -> bool
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Self: IsNextToken<Char, { JsonToken::STRING as u8 }, N, M>
            + SkipWhitespace<Char>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + ScanJsonPropertyKey<Char>
            + IsNextToken<Char, { JsonToken::COLON as u8 }, K, L>
            + ParseJsonNumberAsDoubleOrSmi
            + ParseFastJsonString<Char>
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + PlaceOf
            + CurrentCharacter
            + IsNextToken<Char, { JsonToken::COMMA as u8 }, N2, N2_2>
            + MakeString
            + ScanJsonString
            + IsNextToken<Char, { JsonToken::RBRACE as u8 }, N2_3, N2_4>
            + IsNextToken<Char, { JsonToken::RBRACK as u8 }, N2_5, N2_6>
            + HashObjectStart
            + FastQuotedKeyMatch<Char>
            + FastKeyMatch<Char>
            + ParseFastJsonPropertyValue<Char>,
        Char: GetTokenForCharacter + Invoke<Char, Ptr<Char>>,
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        JsonContinuation<Char>: Type,
        Ptr<u8>: CompareCharsEqual<Char> + CompareCharsEqualUnsigned<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        loop {
            if !self.expect_next::<{ JsonToken::STRING as u8 }, N, M>(optional_2::from_value_2(first_token_msg)) {
                return false;
            }
            first_token_msg = MessageTemplate::JsonParseExpectedDoubleQuotedPropertyName;
            let key = <Self as ScanJsonPropertyKey<Char>>::scan_json_property_key(self, cont);
            if !self.parse_json_property_value::<K, L, N2_3, N2_4, N2_5, N2_6, N2, N2_2, N, M>(key.p()) {
                return false;
            }
            if !self.check::<{ JsonToken::COMMA as u8 }, N2, N2_2>() {
                break;
            }
        }
        true
    }

    #[inline(always)]
    pub unsafe fn parse_unknown_json_object_properties<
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
        &self,
        cont: Ptr<JsonContinuation<Char>>,
        mut first_token_msg: MessageTemplate,
        descriptors: Handle_2<DescriptorArray>,
        nof_descriptors: u16,
    ) -> bool
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Self: IsNextToken<Char, { JsonToken::STRING as u8 }, N, M>
            + SkipWhitespace<Char>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + ScanJsonPropertyKey<Char>
            + IsNextToken<Char, { JsonToken::COLON as u8 }, K, L>
            + ParseJsonNumberAsDoubleOrSmi
            + ParseFastJsonString<Char>
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + PlaceOf
            + CurrentCharacter
            + IsNextToken<Char, { JsonToken::COMMA as u8 }, N2, N2_2>
            + MakeString
            + ScanJsonString
            + IsNextToken<Char, { JsonToken::RBRACE as u8 }, N2_3, N2_4>
            + IsNextToken<Char, { JsonToken::RBRACK as u8 }, N2_5, N2_6>
            + HashObjectStart
            + FastQuotedKeyMatch<Char>
            + FastKeyMatch<Char>
            + ParseFastJsonPropertyValue<Char>,
        Char: GetTokenForCharacter + Invoke<Char, Ptr<Char>>,
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        Ptr<u8>: CompareCharsEqualUnsigned<Char> + CompareCharsEqual<Char>,
        JsonContinuation<Char>: Type,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        // DCHECK_GT(nof_descriptors, 0);
        let idx = InternalIndex::new(0);
        let descriptors_end = InternalIndex::new(nof_descriptors as usize);
        loop {
            'next: {
                if !self.expect_next::<{ JsonToken::STRING as u8 }, N, M>(optional_2::from_value_2(first_token_msg)) {
                    return false;
                }
                first_token_msg = MessageTemplate::JsonParseExpectedDoubleQuotedPropertyName;
                let key = <Self as ScanJsonPropertyKey<Char>>::scan_json_property_key(self, cont);
                // Indices don't participate in fast iterable key checks.
                if key.is_index() {
                    if !self.parse_json_property_value::<K, L, N2_3, N2_4, N2_5, N2_6, N2, N2_2, N, M>(key.p()) {
                        return false;
                    }
                    break 'next;
                }
                // DCHECK_LT(idx, InternalIndex(descriptors->number_of_descriptors()));
                // Check if the key is fast iterable.
                // Some of the checks below are not relevant for the parser, but are
                // requirements for fast iterable keys in general (e.g. for
                // JSON.stringify).
                let property_name = descriptors.get_key(idx);
                let mut is_slow = key.has_escape();
                // Check that the property is enumerable and located in field.
                let details = descriptors.get_details(idx);
                if details.is_dont_enum() || !matches!(details.location(), PropertyLocation::Field) {
                    is_slow = true;
                }
                // Symbol property keys are slow.
                if is_symbol_heap_object(property_name.base) {
                    is_slow = true;
                }
                let mut key_match = false;
                if !is_slow {
                    let no_gc = DisallowGarbageCollection::new();
                    // Property key is known to be fast so far, so it is guaranteed to
                    // be a string.
                    let expected_key = cast::<String, Name, _, Tagged<String>>(property_name);
                    let key_map = expected_key.map();
                    if is_two_byte_string_map(key_map) {
                        // Two-byte keys are slow.
                        is_slow = true;
                    } else {
                        let expected_chars = get_fast_key_chars(self.isolate, expected_key, key_map, no_gc);
                        let key_length = expected_key.length();
                        key_match = self.fast_key_match_json_string(expected_chars, key_length, key);
                    }
                }
                if is_slow {
                    // The key is not fast iterable. Mark it as slow in the descriptor
                    // array.
                    descriptors.set_fast_iterable(FastIterableState::JsonSlow);
                }
                // Finish parsing the property.
                if !self.parse_json_property_value::<K, L, N2_3, N2_4, N2_5, N2_6, N2, N2_2, N, M>(key.p()) {
                    return false;
                }
                // If key is not fast iterable or doesn't match the feedback, we
                // continue on the slow-path.
                if is_slow || !key_match {
                    if self.check::<{ JsonToken::COMMA as u8 }, N2, N2_2>() {
                        return self.parse_slow_json_object_properties::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(
                            cont,
                            first_token_msg,
                        );
                    }
                    // No more properties to scan, we are done.
                    return true;
                }
                idx.inc();
            }
            if !(idx.lt(descriptors_end) && self.check::<{ JsonToken::COMMA as u8 }, N2, N2_2>()) {
                break;
            }
        }
        // Additional, unknown properties. Scan them slow.
        if self.check::<{ JsonToken::COMMA as u8 }, N2, N2_2>() {
            return self.parse_slow_json_object_properties::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(
                cont,
                first_token_msg,
            );
        }
        // All properties are fast iterable. Update DescriptorArray flags.
        let a = InternalIndex::new(descriptors.number_of_descriptors() as usize);
        if idx.eq(a) {
            descriptors.set_fast_iterable_if(FastIterableState::JsonFast, FastIterableState::Unknown);
        }
        true
    }

    pub unsafe fn parse_json_object<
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
        &self,
        place: u32,
        feedback: Handle_2<Map>,
    ) -> MaybeHandle<Object>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Char: Invoke<Char, Ptr<Char>> + GetTokenForCharacter,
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
            + IsNextToken<Char, { JsonToken::STRING as u8 }, N2_5, N2_6>
            + HashObjectStart
            + ParseFastJsonString<Char>
            + PlaceOf
            + FastQuotedKeyMatch<Char>
            + FastKeyMatch<Char>
            + ParseFastJsonPropertyValue<Char>,
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        JsonContinuation<Char>: Type,
        Ptr<u8>: CompareCharsEqual<Char> + CompareCharsEqualUnsigned<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        let check = StackLimitCheck::new(self.isolate);
        if check.has_overflowed() {
            return self.parse_json_value::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>();
        }
        self.consume(JsonToken::LBRACE);
        // Fast-reject the common case where an object starts directly with a property
        // quote (`{"a":...}`) before calling `Check<JsonToken::RBRACE>()`, which
        // otherwise calls `get_next_non_whitespace_token()` and populates `next` even
        // though `parse_fast_json_object_properties` scans from `cursor` directly.
        if <Self as CurrentCharacter>::current_character(self) != b'"' as u32
            && self.check::<{ JsonToken::RBRACE as u8 }, N, M>()
        {
            return MaybeHandle::from_handle(self.factory().new_js_object(
                DirectHandle::from_handle(self.object_constructor),
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
        }
        let result: Tagged<JSObject>;
        {
            rt::scoped!(
                JsonContinuation<Char>,
                cont = JsonContinuation::<Char>::new(
                    self.isolate,
                    JsonContinuationType::ObjectProperty,
                    self.property_stack.size()
                )
            );
            result = self.parse_json_object_properties::<N2_5, N2_6, K, L, N2_3, N2_4, N, M, N2, N2_2>(
                cont.p(),
                place,
                feedback,
            );
            if result.base.is_null() {
                return MaybeHandle::new();
            }
            self.property_stack.resize_no_init(cont.index());
        }
        MaybeHandle::from_handle(handle::<_, Handle_2<JSObject>>(result, self.isolate))
    }

    /// Returns null if there was an exception.
    #[inline(always)]
    pub unsafe fn parse_json_object_properties<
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
        &self,
        cont: Ptr<JsonContinuation<Char>>,
        place: u32,
        mut feedback: Handle_2<Map>,
    ) -> Tagged<JSObject>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Self: HashObjectStart
            + IsNextToken<Char, { JsonToken::STRING as u8 }, N, M>
            + SkipWhitespace<Char>
            + GetErrorMessageWithEllipses
            + CalculateFileLocation
            + ScanJsonPropertyKey<Char>
            + IsNextToken<Char, { JsonToken::COLON as u8 }, K, L>
            + ParseJsonNumberAsDoubleOrSmi
            + ParseFastJsonString<Char>
            + ScanLiteral<Char, 5>
            + ScanLiteral<Char, 6>
            + PlaceOf
            + CurrentCharacter
            + IsNextToken<Char, { JsonToken::COMMA as u8 }, N2, N2_2>
            + FastQuotedKeyMatch<Char>
            + FastKeyMatch<Char>
            + ParseFastJsonPropertyValue<Char>
            + MakeString
            + ScanJsonString
            + IsNextToken<Char, { JsonToken::RBRACE as u8 }, N2_3, N2_4>
            + IsNextToken<Char, { JsonToken::RBRACK as u8 }, N2_5, N2_6>,
        Char: GetTokenForCharacter + Invoke<Char, Ptr<Char>>,
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        Ptr<u8>: CompareCharsEqualUnsigned<Char> + CompareCharsEqual<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
        JsonContinuation<Char>: Type,
    {
        let mut hash: u32 = 0;
        let use_map_cache = feedback.base.is_null();
        if use_map_cache {
            hash = <Self as HashObjectStart>::hash_object_start(self, place);
            feedback = JsonMapCache::lookup(self.isolate, hash);
        }
        let first_token_msg = MessageTemplate::JsonParseExpectedPropNameOrRBrace;
        let success: bool = if !feedback.base.is_null() {
            let descriptors = handle::<_, Handle_2<DescriptorArray>>(feedback.instance_descriptors(), self.isolate);
            let nof_descriptors = feedback.number_of_own_descriptors() as u16;
            if nof_descriptors == 0 {
                // Empty descriptor array is technically fast iterable, but the fast
                // iteration expects at least 1 property.
                self.parse_slow_json_object_properties::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(
                    cont,
                    first_token_msg,
                )
            } else {
                match descriptors.fast_iterable() {
                    FastIterableState::JsonFast => self
                        .parse_fast_json_object_properties::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(
                            cont,
                            first_token_msg,
                            descriptors,
                            nof_descriptors,
                        ),
                    FastIterableState::JsonSlow => self
                        .parse_slow_json_object_properties::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(
                            cont,
                            first_token_msg,
                        ),
                    FastIterableState::Unknown => self
                        .parse_unknown_json_object_properties::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(
                            cont,
                            first_token_msg,
                            descriptors,
                            nof_descriptors,
                        ),
                }
            }
        } else {
            self.parse_slow_json_object_properties::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(
                cont,
                first_token_msg,
            )
        };
        if !success {
            return Tagged::new();
        }
        if !self.expect::<{ JsonToken::RBRACE as u8 }>(optional_2::from_value(
            MessageTemplate::JsonParseExpectedCommaOrRBrace,
        )) {
            return <Tagged<JSObject>>::new();
        }
        let mut result = self.try_build_json_object(cont, DirectHandle::from_handle(feedback));
        if !result.base.is_null() {
            return result;
        }
        if use_map_cache && !feedback.base.is_null() {
            let named_properties =
                self.property_stack.size().wrapping_sub(cont.index()).wrapping_sub(cont.elements as usize) as i32;
            // All maps of one transition tree have the same instance size. So this map
            // must come from the tree for the right number of properties: it goes into
            // the cache, and all objects like this one get it.
            if feedback.number_of_own_descriptors() != named_properties {
                feedback = Handle_2::<Map>::new();
            }
        }
        result = self
            .build_json_object::<{ HeapNumberMode::HeapNumbersGuaranteedUniquelyOwned as u32 }>(
                cont,
                DirectHandle::from_handle(feedback),
            )
            .deref();
        if use_map_cache && (feedback.base.is_null() || result.map().base.base.ne(feedback.deref().base.base)) {
            JsonMapCache::add(self.isolate, hash, result.map());
        }
        result
    }

    pub unsafe fn parse_json_array<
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
        &self,
        place: u32,
    ) -> MaybeHandle<Object>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Char: Invoke<Char, Ptr<Char>> + GetTokenForCharacter,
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
            + IsNextToken<Char, { JsonToken::STRING as u8 }, N2_5, N2_6>
            + ParseFastJsonString<Char>
            + HashObjectStart
            + PlaceOf
            + FastQuotedKeyMatch<Char>
            + FastKeyMatch<Char>
            + ParseFastJsonPropertyValue<Char>,
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        JsonContinuation<Char>: Type,
        Ptr<u8>: CompareCharsEqual<Char> + CompareCharsEqualUnsigned<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        let check = StackLimitCheck::new(self.isolate);
        if check.has_overflowed() {
            return self.parse_json_value::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>();
        }
        self.consume(JsonToken::LBRACK);
        if self.check::<{ JsonToken::RBRACK as u8 }, N2, N2_2>() {
            return MaybeHandle::from_handle(self.new_js_array(
                DirectHandle::from_handle_fixed_array(self.factory().empty_fixed_array()),
                ElementsKind::PACKED_SMI_ELEMENTS,
                0,
            ));
        }
        rt::scoped!(HandleScope, handle_scope = HandleScope::new(self.isolate));
        let start = self.element_stack.size();
        // Avoid allocating HeapNumbers until we really need to.
        let mut saw_double = false;
        let mut success = false;
        // DCHECK_EQ(double_elements.size(), 0);
        // DCHECK_EQ(smi_elements.size(), 0);
        // get_next_non_whitespace_token was performed by Check(JsonToken::RBRACK).
        while matches!(self.peek(), JsonToken::NUMBER) {
            let mut current_double = 0.0f64;
            let mut current_smi: i32 = 0;
            if <Self as ParseJsonNumberAsDoubleOrSmi>::parse_json_number_as_double_or_smi(
                self,
                current_double.p(),
                current_smi.p(),
            ) {
                saw_double = true;
                self.double_elements.push_back(current_double);
            } else if saw_double {
                self.double_elements.push_back(current_smi as f64);
            } else {
                self.smi_elements.push_back(current_smi);
            }
            if self.check::<{ JsonToken::COMMA as u8 }, N2_3, N2_4>() {
                self.get_next_non_whitespace_token();
            } else {
                if !self.expect::<{ JsonToken::RBRACK as u8 }>(optional_2::from_value(
                    MessageTemplate::JsonParseExpectedCommaOrRBrack,
                )) {
                    return MaybeHandle::<Object>::new();
                }
                success = true;
                break;
            }
        }
        if success {
            // We managed to parse the whole array either as Smis or doubles. Empty
            // arrays are handled above, so here we will have some elements.
            // DCHECK(smi_elements.size() != 0 || double_elements.size() != 0);
            let length = self.smi_elements.size().wrapping_add(self.double_elements.size()) as i32;
            let array: Handle_2<JSArray>;
            if !saw_double {
                let elements = self.new_fixed_array_parse_json_array_closure(
                    length as u32,
                    Ptr::to(&mut JsonParserParseJsonArrayClosure::<Char> { this_: self.p() }),
                );
                array = self.new_js_array(
                    DirectHandle::from_handle_fixed_array(elements),
                    ElementsKind::PACKED_SMI_ELEMENTS,
                    length as u32,
                );
            } else {
                array = self.factory().new_js_array_elements_kind(
                    ElementsKind::PACKED_DOUBLE_ELEMENTS,
                    length as u32,
                    length as u32,
                    ArrayStorageAllocationMode::DONT_INITIALIZE_ARRAY_ELEMENTS,
                    AllocationType::Young,
                );
                let elements = cast::<FixedDoubleArray, FixedArrayBase, _, Tagged<FixedDoubleArray>>(array.elements());
                let mut i: i32 = 0;
                for element in rt::values(self.smi_elements.begin_mut(), self.smi_elements.end_mut()) {
                    elements.set(i as u32, element as f64);
                    i = i.wrapping_add(1);
                }
                for element in rt::values(self.double_elements.begin_mut(), self.double_elements.end_mut()) {
                    elements.set(i as u32, element);
                    i = i.wrapping_add(1);
                }
            }
            self.smi_elements.resize(0);
            self.double_elements.resize(0);
            return MaybeHandle::from_handle(handle_scope.close_and_escape(array));
        }
        // Otherwise, we fell out of the while loop above because the next element
        // is not a number. Move the smi_elements and double_elements to
        // element_stack and continue parsing the next element.
        for element in rt::values(self.smi_elements.begin_mut(), self.smi_elements.end_mut()) {
            self.element_stack
                .emplace_back_handle(Ptr::to(&mut handle::<_, Handle<Smi>>(Smi::from_int(element), self.isolate)));
        }
        self.smi_elements.resize(0);
        for element in rt::values(self.double_elements.begin_mut(), self.double_elements.end_mut()) {
            self.element_stack.emplace_back_handle(Ptr::to(&mut self.factory().new_number_young(element)));
        }
        self.double_elements.resize(0);
        let mut value = Handle::<Object>::new();
        let mut same_place = JsonParserParseJsonArrayClosure_2::<Char> { place, _of: PhantomData };
        if !self
            .parse_json_value_recursive::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(same_place.p(), Handle_2::new())
            .to_handle_2(value.p())
        {
            return MaybeHandle::new();
        }
        self.element_stack.emplace_back(value.p());
        while self.check::<{ JsonToken::COMMA as u8 }, N2_3, N2_4>() {
            let mut feedback = Handle_2::<Map>::new();
            if is_js_object(value.deref_object()) {
                let maybe_feedback = cast::<JSObject, Object, _, Tagged<JSObject>>(value.deref_object()).map();
                // Don't consume feedback from objects with a map that's detached
                // from the transition tree.
                if !maybe_feedback.is_detached(self.isolate) {
                    feedback = handle::<_, Handle_2<Map>>(maybe_feedback, self.isolate);
                }
            }
            if !self
                .parse_json_value_recursive::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(same_place.p(), feedback)
                .to_handle_2(value.p())
            {
                return MaybeHandle::new();
            }
            self.element_stack.emplace_back(value.p());
        }
        if !self.expect::<{ JsonToken::RBRACK as u8 }>(optional_2::from_value(
            MessageTemplate::JsonParseExpectedCommaOrRBrack,
        )) {
            return MaybeHandle::<Object>::new();
        }
        let result = self.build_json_array(start);
        self.element_stack.resize_2(start);
        MaybeHandle::from_handle_2(handle_scope.close_and_escape_handle::<_, TaggedObject>(result))
    }

    /// Parse a single JSON value from input (grammar production JSONValue).
    /// A JSON value is either a (double-quoted) string literal, a number literal,
    /// one of "true", "false", or "null", or an object or array literal.
    pub unsafe fn parse_json_value<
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
        &self,
    ) -> MaybeHandle<Object>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Char: Invoke<Char, Ptr<Char>> + GetTokenForCharacter,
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
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        JsonContinuation<Char>: Type,
        Ptr<u8>: CompareCharsEqual<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        rt::object!(cont = JsonContinuations::<Char>::construct(self.isolate));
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
        // Record the start position and end position for the primitive values.
        // Workaround for -Wunused-but-set-variable on old gcc versions (version < 8).
        // element_val_node_stack is used to track all the elements's
        // parse nodes. And we use this to construct the JSArray's
        // parse node and value snapshot.
        rt::object!(
            SmallVector<Handle<Object>, 16>,
            element_val_node_stack = <SmallVector<Handle<Object>, 16>>::construct()
        );
        // property_val_node_stack is used to track all the property
        // value's parse nodes. And we use this to construct the
        // JSObject's parse node and value snapshot.
        rt::object!(
            SmallVector<Handle<Object>, 16>,
            property_val_node_stack = <SmallVector<Handle<Object>, 16>>::construct()
        );
        loop {
            // Produce a json value.
            //
            // Iterate until a value is produced. Starting but not immediately finishing
            // objects and arrays will cause the loop to continue until a first member
            // is completed.
            'outer: loop {
                self.get_next_non_whitespace_token();
                // The switch is immediately followed by 'break' so we can use 'break' to
                // break out of the loop, and 'continue' to continue the loop.

                match self.peek() {
                    JsonToken::STRING => {
                        self.consume(JsonToken::STRING);
                        value = Handle::<Object>::from_handle(<Self as MakeString>::make_string(
                            self,
                            Ptr::to(&mut <Self as ScanJsonString>::scan_json_string(self, false, 0)),
                            Handle_2::<String>::new(),
                        ));
                    }
                    JsonToken::NUMBER => {
                        value = self.parse_json_number();
                    }
                    JsonToken::LBRACE => 'switch: {
                        self.consume(JsonToken::LBRACE);
                        if self.check::<{ JsonToken::RBRACE as u8 }, N, M>() {
                            // TODO(verwaest): Directly use the map instead.
                            value = Handle::<Object>::from_handle(self.factory().new_js_object(
                                DirectHandle::from_handle(self.object_constructor),
                                AllocationType::Young,
                                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                            ));
                            break 'switch;
                        }
                        // Start parsing an object with properties.
                        cont.make(JsonContinuationType::ObjectProperty, self.property_stack.size());
                        // Parse the property key.
                        // get_next_non_whitespace_token was already performed by
                        // Check(JsonToken::RBRACE).
                        if !self.expect::<{ JsonToken::STRING as u8 }>(optional_2::from_value(
                            MessageTemplate::JsonParseExpectedPropNameOrRBrace,
                        )) {
                            return MaybeHandle::<Object>::new();
                        }
                        self.property_stack.emplace_back_4::<JsonString, _>(Ptr::to(
                            &mut <Self as ScanJsonPropertyKey<Char>>::scan_json_property_key(self, cont.current_mut()),
                        ));
                        if !self.expect_next::<{ JsonToken::COLON as u8 }, K, L>(optional_2::from_value(
                            MessageTemplate::JsonParseExpectedColonAfterPropertyName,
                        )) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Continue to start producing the first property value.
                        continue 'outer;
                    }
                    JsonToken::LBRACK => 'switch: {
                        self.consume(JsonToken::LBRACK);
                        if self.check::<{ JsonToken::RBRACK as u8 }, N2, N2_2>() {
                            value = Handle::<Object>::from_handle(self.factory().new_js_array(
                                0,
                                ElementsKind::PACKED_SMI_ELEMENTS,
                                AllocationType::Young,
                            ));
                            break 'switch;
                        }
                        // Start parsing an array with elements.
                        cont.make(JsonContinuationType::ArrayElement, self.element_stack.size());
                        // Continue to start producing the first array element.
                        continue 'outer;
                    }
                    JsonToken::TRUE_LITERAL => {
                        self.scan_literal::<5>(Ptr::new(rt::literal(b"true\0")));
                        value = Handle::<Object>::from_handle(self.factory().true_value());
                    }
                    JsonToken::FALSE_LITERAL => {
                        self.scan_literal::<6>(Ptr::new(rt::literal(b"false\0")));
                        value = Handle::<Object>::from_handle(self.factory().false_value());
                    }
                    JsonToken::NULL_LITERAL => {
                        self.scan_literal::<5>(Ptr::new(rt::literal(b"null\0")));
                        value = Handle::<Object>::from_handle(self.factory().null_value());
                    }
                    JsonToken::COLON
                    | JsonToken::COMMA
                    | JsonToken::ILLEGAL
                    | JsonToken::RBRACE
                    | JsonToken::RBRACK
                    | JsonToken::EOS => {
                        self.report_unexpected_character(<Self as CurrentCharacter>::current_character(self));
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
                match <JsonContinuation<Char> as Type>::type_(&cont.current_mut()) {
                    JsonContinuationType::Return => return MaybeHandle::from_handle_2(cont.close_and_escape(value)),
                    JsonContinuationType::ObjectProperty => 'switch: {
                        // Store the previous property value into its property info.
                        self.property_stack.back_mut().m().value = value;
                        if self.check::<{ JsonToken::COMMA as u8 }, N2_3, N2_4>() {
                            // Parse the property key.
                            if !self.expect_next::<{ JsonToken::STRING as u8 }, N2_5, N2_6>(optional_2::from_value(
                                MessageTemplate::JsonParseExpectedDoubleQuotedPropertyName,
                            )) {
                                return MaybeHandle::<Object>::new();
                            }
                            self.property_stack.emplace_back_4::<JsonString, _>(Ptr::to(
                                &mut <Self as ScanJsonPropertyKey<Char>>::scan_json_property_key(
                                    self,
                                    cont.current_mut(),
                                ),
                            ));
                            if !self.expect_next::<{ JsonToken::COLON as u8 }, K, L>(optional_2::from_value(
                                MessageTemplate::JsonParseExpectedColonAfterPropertyName,
                            )) {
                                return MaybeHandle::<Object>::new();
                            }
                            // Break to start producing the subsequent property value.
                            break 'switch;
                        }
                        let mut feedback = Handle_2::<Map>::new();
                        if cont.has_array_feedback(self.element_stack.size())
                            && is_js_object((*self.element_stack.back_mut()).deref_object())
                        {
                            let maybe_feedback = cast::<JSObject, Object, _, Tagged<JSObject>>(
                                (*self.element_stack.back_mut()).deref_object(),
                            )
                            .map();
                            // Don't consume feedback from objects with a map that's detached
                            // from the transition tree.
                            if !maybe_feedback.is_detached(self.isolate) {
                                feedback = handle::<_, Handle_2<Map>>(maybe_feedback, self.isolate);
                            }
                        }
                        let object =
                            self.try_build_json_object(cont.current_mut(), DirectHandle::from_handle(feedback));
                        value = Handle::<Object>::from_handle::<JSObject>(if object.base.is_null() {
                            self.build_json_object::<{ HeapNumberMode::HeapNumbersGuaranteedUniquelyOwned as u32 }>(
                                cont.current_mut(),
                                DirectHandle::from_handle(feedback),
                            )
                        } else {
                            handle::<_, Handle_2<JSObject>>(object, self.isolate)
                        });
                        if !self.expect::<{ JsonToken::RBRACE as u8 }>(optional_2::from_value(
                            MessageTemplate::JsonParseExpectedCommaOrRBrace,
                        )) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the object.
                        let start = cont.current_mut().index();
                        value = cont.pop_and_escape(value);
                        self.property_stack.resize_2(start);
                        // Consume the produced object.
                        continue 'outer;
                    }
                    JsonContinuationType::ArrayElement => 'switch: {
                        // Store the previous element on the stack.
                        self.element_stack.emplace_back(value.p());
                        // Break to start producing the subsequent element value.
                        if self.check::<{ JsonToken::COMMA as u8 }, N2_3, N2_4>() {
                            break 'switch;
                        }
                        let start = cont.current_mut().index();
                        value = self.build_json_array(start);
                        if !self.expect::<{ JsonToken::RBRACK as u8 }>(optional_2::from_value(
                            MessageTemplate::JsonParseExpectedCommaOrRBrack,
                        )) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the array.
                        value = cont.pop_and_escape(value);
                        self.element_stack.resize_2(start);
                        // Consume the produced array.
                        continue 'outer;
                    }
                }
                // Done consuming a value. Produce next value.
                break;
            }
        }
    }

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
        &self,
    ) -> MaybeHandle<Object>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Char: Invoke<Char, Ptr<Char>> + GetTokenForCharacter,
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
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        JsonContinuation<Char>: Type,
        Ptr<u8>: CompareCharsEqual<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        rt::object!(cont = JsonContinuations::<Char>::construct(self.isolate));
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
            element_val_node_stack = <SmallVector<Handle<Object>, 16>>::construct()
        );
        // property_val_node_stack is used to track all the property
        // value's parse nodes. And we use this to construct the
        // JSObject's parse node and value snapshot.
        rt::object!(
            SmallVector<Handle<Object>, 16>,
            property_val_node_stack = <SmallVector<Handle<Object>, 16>>::construct()
        );
        loop {
            // Produce a json value.
            //
            // Iterate until a value is produced. Starting but not immediately finishing
            // objects and arrays will cause the loop to continue until a first member
            // is completed.
            'outer: loop {
                self.get_next_non_whitespace_token();
                // The switch is immediately followed by 'break' so we can use 'break' to
                // break out of the loop, and 'continue' to continue the loop.

                start_position = self.position();
                match self.peek() {
                    JsonToken::STRING => {
                        self.consume(JsonToken::STRING);
                        value = Handle::<Object>::from_handle(<Self as MakeString>::make_string(
                            self,
                            Ptr::to(&mut <Self as ScanJsonString>::scan_json_string(self, false, 0)),
                            Handle_2::<String>::new(),
                        ));
                        let end_position = self.position();
                        val_node = Handle::<Object>::from_handle(self.isolate.factory().new_sub_string_handle(
                            self.source,
                            start_position,
                            end_position,
                        ));
                    }
                    JsonToken::NUMBER => {
                        value = self.parse_json_number();
                        let end_position = self.position();
                        val_node = Handle::<Object>::from_handle(self.isolate.factory().new_sub_string_handle(
                            self.source,
                            start_position,
                            end_position,
                        ));
                    }
                    JsonToken::LBRACE => 'switch: {
                        self.consume(JsonToken::LBRACE);
                        if self.check::<{ JsonToken::RBRACE as u8 }, N, M>() {
                            // TODO(verwaest): Directly use the map instead.
                            value = Handle::<Object>::from_handle(self.factory().new_js_object(
                                DirectHandle::from_handle(self.object_constructor),
                                AllocationType::Young,
                                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
                            ));
                            val_node = Handle::<Object>::from_handle(HashTable::<
                                ObjectTwoHashTable,
                                ObjectMultiHashTableShape,
                            >::make(
                                self.isolate,
                                0,
                                AllocationType::Young,
                                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                            ));
                            break 'switch;
                        }
                        // Start parsing an object with properties.
                        cont.make(JsonContinuationType::ObjectProperty, self.property_stack.size());
                        // Parse the property key.
                        // get_next_non_whitespace_token was already performed by
                        // Check(JsonToken::RBRACE).
                        if !self.expect::<{ JsonToken::STRING as u8 }>(optional_2::from_value(
                            MessageTemplate::JsonParseExpectedPropNameOrRBrace,
                        )) {
                            return MaybeHandle::<Object>::new();
                        }
                        self.property_stack.emplace_back_4::<JsonString, _>(Ptr::to(
                            &mut <Self as ScanJsonPropertyKey<Char>>::scan_json_property_key(self, cont.current_mut()),
                        ));
                        property_val_node_stack.emplace_back(Ptr::to(&mut Handle::<Object>::new()));
                        if !self.expect_next::<{ JsonToken::COLON as u8 }, K, L>(optional_2::from_value(
                            MessageTemplate::JsonParseExpectedColonAfterPropertyName,
                        )) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Continue to start producing the first property value.
                        continue 'outer;
                    }
                    JsonToken::LBRACK => 'switch: {
                        self.consume(JsonToken::LBRACK);
                        if self.check::<{ JsonToken::RBRACK as u8 }, N2, N2_2>() {
                            value = Handle::<Object>::from_handle(self.factory().new_js_array(
                                0,
                                ElementsKind::PACKED_SMI_ELEMENTS,
                                AllocationType::Young,
                            ));
                            val_node = Handle::<Object>::from_handle(self.factory().new_fixed_array(
                                0,
                                AllocationType::Young,
                                AllocationHint::new(),
                            ));
                            break 'switch;
                        }
                        // Start parsing an array with elements.
                        cont.make(JsonContinuationType::ArrayElement, self.element_stack.size());
                        // Continue to start producing the first array element.
                        continue 'outer;
                    }
                    JsonToken::TRUE_LITERAL => {
                        self.scan_literal::<5>(Ptr::new(rt::literal(b"true\0")));
                        value = Handle::<Object>::from_handle(self.factory().true_value());
                        val_node = Handle::<Object>::from_handle(self.isolate.factory().true_string());
                    }
                    JsonToken::FALSE_LITERAL => {
                        self.scan_literal::<6>(Ptr::new(rt::literal(b"false\0")));
                        value = Handle::<Object>::from_handle(self.factory().false_value());
                        val_node = Handle::<Object>::from_handle(self.isolate.factory().false_string());
                    }
                    JsonToken::NULL_LITERAL => {
                        self.scan_literal::<5>(Ptr::new(rt::literal(b"null\0")));
                        value = Handle::<Object>::from_handle(self.factory().null_value());
                        val_node = Handle::<Object>::from_handle(self.isolate.factory().null_string());
                    }
                    JsonToken::COLON
                    | JsonToken::COMMA
                    | JsonToken::ILLEGAL
                    | JsonToken::RBRACE
                    | JsonToken::RBRACK
                    | JsonToken::EOS => {
                        self.report_unexpected_character(<Self as CurrentCharacter>::current_character(self));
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
                match <JsonContinuation<Char> as Type>::type_(&cont.current_mut()) {
                    JsonContinuationType::Return => {
                        // DCHECK(!val_node.is_null());
                        let mut t = cont.close_and_escape_with_val_node(value, val_node);
                        Ptr::to(&mut tie_with_2_args(value.p(), self.parsed_val_node.p()))
                            .assign_pair::<_, Object>(t.p());
                        return MaybeHandle::from_handle_2(value);
                    }
                    JsonContinuationType::ObjectProperty => 'switch: {
                        // Store the previous property value into its property info.
                        self.property_stack.back_mut().m().value = value;
                        *property_val_node_stack.back_mut().m() = val_node;
                        if self.check::<{ JsonToken::COMMA as u8 }, N2_3, N2_4>() {
                            // Parse the property key.
                            if !self.expect_next::<{ JsonToken::STRING as u8 }, N2_5, N2_6>(optional_2::from_value(
                                MessageTemplate::JsonParseExpectedDoubleQuotedPropertyName,
                            )) {
                                return MaybeHandle::<Object>::new();
                            }
                            self.property_stack.emplace_back_4::<JsonString, _>(Ptr::to(
                                &mut <Self as ScanJsonPropertyKey<Char>>::scan_json_property_key(
                                    self,
                                    cont.current_mut(),
                                ),
                            ));
                            property_val_node_stack.emplace_back(Ptr::to(&mut Handle::<Object>::new()));
                            if !self.expect_next::<{ JsonToken::COLON as u8 }, K, L>(optional_2::from_value(
                                MessageTemplate::JsonParseExpectedColonAfterPropertyName,
                            )) {
                                return MaybeHandle::<Object>::new();
                            }
                            // Break to start producing the subsequent property value.
                            break 'switch;
                        }
                        let mut feedback = Handle_2::<Map>::new();
                        if cont.has_array_feedback(self.element_stack.size())
                            && is_js_object((*self.element_stack.back_mut()).deref_object())
                        {
                            let maybe_feedback = cast::<JSObject, Object, _, Tagged<JSObject>>(
                                (*self.element_stack.back_mut()).deref_object(),
                            )
                            .map();
                            // Don't consume feedback from objects with a map that's detached
                            // from the transition tree.
                            if !maybe_feedback.is_detached(self.isolate) {
                                feedback = handle::<_, Handle_2<Map>>(maybe_feedback, self.isolate);
                            }
                        }
                        let object = self.try_build_json_object_should_track_json_source(
                            cont.current_mut(),
                            DirectHandle::from_handle(feedback),
                        );
                        value = Handle::<Object>::from_handle::<JSObject>(if object.base.is_null() {
                            self.build_json_object::<{ HeapNumberMode::NormalHeapNumbers as u32 }>(
                                cont.current_mut(),
                                DirectHandle::from_handle(feedback),
                            )
                        } else {
                            handle::<_, Handle_2<JSObject>>(object, self.isolate)
                        });
                        if !self.expect::<{ JsonToken::RBRACE as u8 }>(optional_2::from_value(
                            MessageTemplate::JsonParseExpectedCommaOrRBrace,
                        )) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the object.
                        let start = cont.current_mut().index();
                        let num_properties = self.property_stack.size().wrapping_sub(start) as i32;
                        let mut table = HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::make(
                            self.isolate(),
                            num_properties as u32,
                            AllocationType::Young,
                            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
                        );
                        for i in 0..num_properties {
                            let property = self.property_stack.index_mut(start.wrapping_add(i as usize));
                            let property_val_node = DirectHandle::<Object, Handle<Object>>::from_handle(
                                *property_val_node_stack.index_mut(start.wrapping_add(i as usize)),
                            );
                            let property_snapshot = DirectHandle::<Object, Handle<Object>>::from_handle(property.value);
                            let key: DirectHandle<String> = if property.string.is_index() {
                                self.factory().uint32_to_string(property.string.index(), true)
                            } else {
                                <DirectHandle<String>>::from_handle(<Self as MakeString>::make_string(
                                    self,
                                    property.string.p(),
                                    Handle_2::<String>::new(),
                                ))
                            };
                            table = ObjectMultiHashTableBase::put(
                                self.isolate(),
                                table,
                                DirectHandle::from_direct_handle(key),
                                Ptr::to(&mut array_2 { __elems: [property_val_node, property_snapshot] }),
                            );
                        }
                        property_val_node_stack.resize_2(start);
                        let mut t = cont.pop_and_escape_with_val_node_object_two_hash_table(value, table);
                        Ptr::to(&mut tie_with_2_args(value.p(), val_node.p()))
                            .assign_pair::<_, ObjectTwoHashTable>(t.p());
                        self.property_stack.resize_2(start);
                        // Consume the produced object.
                        continue 'outer;
                    }
                    JsonContinuationType::ArrayElement => 'switch: {
                        // Store the previous element on the stack.
                        self.element_stack.emplace_back(value.p());
                        element_val_node_stack.emplace_back(val_node.p());
                        // Break to start producing the subsequent element value.
                        if self.check::<{ JsonToken::COMMA as u8 }, N2_3, N2_4>() {
                            break 'switch;
                        }
                        let start = cont.current_mut().index();
                        value = self.build_json_array(start);
                        if !self.expect::<{ JsonToken::RBRACK as u8 }>(optional_2::from_value(
                            MessageTemplate::JsonParseExpectedCommaOrRBrack,
                        )) {
                            return MaybeHandle::<Object>::new();
                        }
                        // Return the array.
                        let num_elements = self.element_stack.size().wrapping_sub(start) as i32;
                        let val_node_and_snapshot_array =
                            <DirectHandle<FixedArray>>::from_handle(self.factory().new_fixed_array(
                                num_elements.wrapping_mul(2) as u32,
                                AllocationType::Young,
                                AllocationHint::new(),
                            ));
                        let raw_val_node_and_snapshot_array = val_node_and_snapshot_array.deref();
                        for i in 0..num_elements {
                            raw_val_node_and_snapshot_array.set_value(
                                i.wrapping_mul(2) as u32,
                                (*element_val_node_stack.index_mut(start.wrapping_add(i as usize))).deref_object(),
                                DEFAULT_MODE,
                            );
                            raw_val_node_and_snapshot_array.set_value(
                                i.wrapping_mul(2).wrapping_add(1) as u32,
                                (*self.element_stack.index_mut(start.wrapping_add(i as usize))).deref_object(),
                                DEFAULT_MODE,
                            );
                        }
                        element_val_node_stack.resize_2(start);
                        let mut t = cont.pop_and_escape_with_val_node(value, val_node_and_snapshot_array);
                        Ptr::to(&mut tie_with_2_args(value.p(), val_node.p())).assign_pair::<_, FixedArray>(t.p());
                        self.element_stack.resize_2(start);
                        // Consume the produced array.
                        continue 'outer;
                    }
                }
                // Done consuming a value. Produce next value.
                break;
            }
        }
    }

    /// A JSON number (production JSONNumber) is a subset of the valid JavaScript
    /// decimal number literals.
    /// It includes an optional minus sign, must have at least one
    /// digit before and after a decimal point, may not have prefixed zeros (unless
    /// the integer part is zero), and may include an exponent part (e.g., "e-10").
    /// Hexadecimal and octal numbers are not allowed.
    pub unsafe fn parse_json_number(&self) -> Handle<Object>
    where
        Self: ParseJsonNumberAsDoubleOrSmi,
    {
        let mut double_number = 0.0f64;
        let mut smi_number: i32 = 0;
        if <Self as ParseJsonNumberAsDoubleOrSmi>::parse_json_number_as_double_or_smi(
            self,
            double_number.p(),
            smi_number.p(),
        ) {
            return Handle::from_handle(self.factory().new_heap_number_young(double_number));
        }
        Handle::from_handle_smi(handle(Smi::from_int(smi_number), self.isolate))
    }

    pub unsafe fn decode_string(
        &self,
        string: Ptr<JsonString>,
        intermediate: Handle_2<SeqOneByteString>,
        hint: Handle_2<String>,
    ) -> Handle_2<String>
    where
        *mut u8: CopyChars<Char>,
        Self: DecodeString,
    {
        let no_gc = DisallowGarbageCollection::new();
        let dest = intermediate.get_chars(no_gc);
        if !string.has_escape() {
            // DCHECK(!string.internalize());
            <*mut u8 as CopyChars<Char>>::copy_chars(
                dest.raw(),
                self.chars.offset(string.start() as isize).raw(),
                string.length() as usize,
            );
            return Handle_2::from_handle(intermediate);
        }
        <Self as DecodeString>::decode_string(self, dest, string.start(), string.length());
        if !string.internalize() {
            return Handle_2::from_handle(intermediate);
        }
        let data = Vector::with_data(dest, string.length() as usize);
        if !hint.base.is_null() && matches_(data, DirectHandle::from_handle(hint)) {
            return hint;
        }
        // DCHECK_EQ(intermediate->length(), string.length());
        self.factory().internalize_string_seq_one_byte_string(intermediate)
    }

    pub unsafe fn decode_string_seq_two_byte_string(
        &self,
        string: Ptr<JsonString>,
        intermediate: Handle_2<SeqTwoByteString>,
        hint: Handle_2<String>,
    ) -> Handle_2<String>
    where
        *mut u16: CopyChars<Char>,
        Self: DecodeStringU16,
    {
        let no_gc = DisallowGarbageCollection::new();
        let dest = intermediate.get_chars(no_gc);
        if !string.has_escape() {
            // DCHECK(!string.internalize());
            <*mut u16 as CopyChars<Char>>::copy_chars(
                dest.raw(),
                self.chars.offset(string.start() as isize).raw(),
                string.length() as usize,
            );
            return Handle_2::from_handle(intermediate);
        }
        <Self as DecodeStringU16>::decode_string(self, dest, string.start(), string.length());
        if !string.internalize() {
            return Handle_2::from_handle(intermediate);
        }
        let data = Vector::with_data(dest, string.length() as usize);
        if !hint.base.is_null() && matches_(data, DirectHandle::from_handle(hint)) {
            return hint;
        }
        // DCHECK_EQ(intermediate->length(), string.length());
        self.factory().internalize_string_seq_two_byte_string(intermediate)
    }

    pub unsafe fn parse<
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
        isolate: Ptr<Isolate>,
        source: Handle_2<String>,
        reviver: Handle<Object>,
        script_details: OptionalScriptDetails,
    ) -> MaybeHandle<Object>
    where
        __split_buffer<JsonContinuation<Char>>: rt::Destroy,
        Self: rt::Destroy
            + Construct
            + MakeString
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
            + IsNextToken<Char, { JsonToken::STRING as u8 }, N2_5, N2_6>
            + ParseFastJsonString<Char>
            + HashObjectStart
            + PlaceOf
            + FastQuotedKeyMatch<Char>
            + FastKeyMatch<Char>
            + ParseFastJsonPropertyValue<Char>,
        Char: Invoke<Char, Ptr<Char>> + GetTokenForCharacter,
        Ptr<Char>: CompareCharsEqualUnsigned<u8>,
        JsonContinuation<Char>: Type,
        Ptr<u8>: CompareCharsEqual<Char> + CompareCharsEqualUnsigned<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        let _high_throughput_scope = rt::scoped(HighAllocationThroughputScope::new(V8::get_current_platform()));
        let mut collect_source_strings = is_callable(reviver.deref_object());
        if is_js_function(reviver.deref_object()) {
            let reviver_sfi = Handle_2::with_object(
                cast::<JSFunction, Object, _, Tagged<JSFunction>>(reviver.deref_object()).shared(),
                isolate,
            );
            if reviver_sfi.can_only_access_fixed_formal_parameters()
                && reviver_sfi.internal_formal_parameter_count_without_receiver() < 3
            {
                // The reviver function has only one or two arguments, so we don't need
                // to collect the information on the source for each primitive value.
                //
                // Note that on the first run, we don't get here because the optimizers
                // have not set enough information on the shared function info.  So we
                // will do the slow JSON parsing initially until the compiler has
                // optimized more.
                collect_source_strings = false;
            }
        }
        let mut result = Handle::<Object>::new();
        let val_node: MaybeHandle<Object>;
        {
            rt::object!(Self, parser = <Self as Construct>::construct(isolate, source, script_details));
            if !parser
                .parse_json::<N, M, K, L, N2, N2_2, N2_3, N2_4, N2_5, N2_6>(collect_source_strings)
                .to_2(result.p())
            {
                // DCHECK((isolate)->has_exception());
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            val_node = parser.parsed_val_node;
            if V8_FLAGS.trace_json_parse_internalization.to_value() {
                printf(c"[JSON.parse internalization] source length=%d remaining budget for heuristic-based string internalization=%u\n".p(), rt::va!(source.length(), parser.remaining_heuristic_internalizations));
            }
        }
        if is_callable(reviver.deref_object()) {
            return JsonParseInternalizer::internalize(
                isolate,
                DirectHandle::from_handle(result),
                reviver,
                source,
                val_node,
                collect_source_strings,
            );
        }
        MaybeHandle::from_handle_2(result)
    }
}

pub const END_OF_STRING: u32 = u32::MAX;

pub const INVALID_UNICODE_CHARACTER: u32 = u32::MAX;

impl JsonParser<u8> {
    #[inline]
    pub unsafe fn current_character(&self) -> u32 {
        if self.is_at_end() {
            return END_OF_STRING;
        }
        *self.cursor as u32
    }

    pub const MIN_ORIGINAL_SOURCE_LENGTH_FOR_CONTEXT: i32 = MAX_CONTEXT_CHARACTERS * 2 + 1;

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn update_pointers_callback_plain(p0: *mut rt::c_void) { Self::update_pointers_callback(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn update_pointers(&self) {
        let no_gc = DisallowGarbageCollection::new();
        let chars = cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(self.source).get_chars(no_gc);
        if self.chars != chars {
            let position = rt::ptr_diff(self.cursor, self.chars) as usize;
            let length = rt::ptr_diff(self.end, self.chars) as usize;
            self.m().chars = chars;
            self.m().cursor = self.chars.add(position);
            self.m().end = self.chars.add(length);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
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
        // DCHECK_IMPLIES(v8_flags.shared_string_table && !v8_flags.fuzzing, isolate->is_shared_space_isolate());
        if StringShape::new(self.source.deref()).is_external() {
            self.m().chars =
                cast::<ExternalOneByteString, String, _, Tagged<ExternalOneByteString>>(self.source.deref())
                    .get_chars();
            self.m().chars_may_relocate = false;
        } else {
            let no_gc = DisallowGarbageCollection::new();
            isolate.main_thread_local_heap().add_gc_epilogue_callback(
                Some(Self::update_pointers_callback_plain),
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

    pub unsafe fn get_error_message_with_ellipses(
        &self,
        arg: Ptr<DirectHandle<Object, Handle<Object>>>,
        arg2: Ptr<DirectHandle<Object, Handle<Object>>>,
        pos: i32,
    ) -> MessageTemplate {
        let mut message = MessageTemplate::None;
        let factory = self.factory();
        *arg.m() =
            DirectHandle::from_handle_string(factory.lookup_single_character_string_from_code(*self.cursor as u16));
        let origin_source_length = self.original_source.length() as i32;
        // Only provide context for strings with at least
        // MIN_ORIGINAL_SOURCE_LENGTH_FOR_CONTEXT characters in length.
        if origin_source_length >= Self::MIN_ORIGINAL_SOURCE_LENGTH_FOR_CONTEXT {
            let mut substring_start: i32 = 0;
            let mut substring_end = origin_source_length;
            if pos < MAX_CONTEXT_CHARACTERS {
                message = MessageTemplate::JsonParseUnexpectedTokenStartStringWithContext;
                // Output the string followed by ellipses.
                substring_end = pos + MAX_CONTEXT_CHARACTERS;
            } else if pos >= MAX_CONTEXT_CHARACTERS && pos < origin_source_length - MAX_CONTEXT_CHARACTERS {
                message = MessageTemplate::JsonParseUnexpectedTokenSurroundStringWithContext;
                // Add context before and after position of bad token surrounded by
                // ellipses.
                substring_start = pos - MAX_CONTEXT_CHARACTERS;
                substring_end = pos + MAX_CONTEXT_CHARACTERS;
            } else {
                message = MessageTemplate::JsonParseUnexpectedTokenEndStringWithContext;
                // Add ellipses followed by some context before bad token.
                substring_start = pos - MAX_CONTEXT_CHARACTERS;
            }
            *arg2.m() = DirectHandle::from_handle_string(factory.new_sub_string_handle(
                self.original_source,
                substring_start as u32,
                substring_end as u32,
            ));
        } else {
            *arg2.m() = DirectHandle::from_handle_string(self.original_source);
            // Output the entire string without ellipses but provide the token which
            // was unexpected.
            message = MessageTemplate::JsonParseUnexpectedTokenShortString;
        }
        message
    }

    /// Calculate line and column based on the current cursor position.
    /// Both values start at 1.
    pub unsafe fn calculate_file_location(
        &self,
        line: Ptr<DirectHandle<Object, Handle<Object>>>,
        column: Ptr<DirectHandle<Object, Handle<Object>>>,
    ) {
        // JSON allows only \r and \n as line terminators.
        // (See https://www.json.org/json-en.html - "whitespace")
        let mut line_number: i32 = 1;
        let start = self.chars.offset(if is_sliced_string_heap_object(self.original_source.deref().base) {
            (*cast::<SlicedString, String, _, Tagged<SlicedString>>(self.original_source.deref()).arrow()).offset()
        } else {
            0i32
        } as isize);
        let mut last_line_break = start;
        let mut cursor = start;
        let end = self.cursor; // cursor points to the position of the error.
        while cursor < end {
            if *cursor == 13 && cursor < end.sub(1) && *cursor.add(1) == b'\n' {
                // \r\n counts as a single line terminator, as of
                // https://tc39.es/ecma262/#sec-line-terminators. JSON itself does not
                // have a notion of lines or line terminators.
                cursor = cursor.add(1);
            }
            if *cursor == 13 || *cursor == b'\n' {
                line_number = line_number.wrapping_add(1);
                last_line_break = cursor.add(1);
            }
            cursor = cursor.add(1);
        }
        let column_number: i32 = 1i32.wrapping_add(rt::ptr_diff(cursor, last_line_break) as i32);
        *line.m() =
            DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::from_int(line_number), self.isolate()));
        *column.m() =
            DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::from_int(column_number), self.isolate()));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(&self) {
        if self.chars_may_relocate {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
            self.isolate()
                .main_thread_local_heap()
                .remove_gc_epilogue_callback(Some(Self::update_pointers_callback_plain), self.p().cast());
        } else {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
        }
        self.smi_elements.destroy();
        self.double_elements.destroy();
        self.property_stack.destroy();
        self.element_stack.destroy();
    }

    /// Parse any JSON value.
    pub unsafe fn scan_json_property_key(&self, cont: Ptr<JsonContinuation<u8>>) -> JsonString {
        let start = self.cursor;
        let mut first = self.current_character();
        if first == 92 && self.next_character() == b'u' as u32 {
            first = self.scan_unicode_character();
        }
        if is_decimal_digit(first) {
            if first == b'0' as u32 {
                if self.next_character() == b'"' as u32 {
                    self.advance();
                    // Record element information.
                    cont.m().elements = cont.elements.wrapping_add(1);
                    // DCHECK_LE(0, cont->max_index);
                    return JsonString::with_index(0);
                }
            } else {
                let mut index = first.wrapping_sub(b'0' as u32);
                loop {
                    self.m().cursor = find_if_3(self.cursor.add(1), self.end, {
                        let index = index.p();
                        move |c: u8| !is_decimal_digit(c as u32) || !try_add_array_index_char_u8(index, c)
                    });
                    if self.current_character() == b'"' as u32 {
                        self.advance();
                        // Record element information.
                        cont.m().elements = cont.elements.wrapping_add(1);
                        cont.m().max_index = cont.max_index.max(index);
                        return JsonString::with_index(index);
                    }
                    if self.current_character() == 92 && self.next_character() == b'u' as u32 {
                        let c = self.scan_unicode_character();
                        if is_decimal_digit(c) && try_add_array_index_char_u32(index.p(), c) {
                            continue;
                        }
                    }
                    break;
                }
            }
        }
        // Reset cursor to start if the key is not an index.
        self.m().cursor = start;
        self.scan_json_string(true, 0)
    }

    #[inline(always)]
    pub unsafe fn skip_whitespace(&self, cursor: Ptr<LocalCursor<u8>>) {
        let end = self.end;
        if *cursor.to_ptr_ref() < end && (*cursor).deref() <= b' ' {
            while *cursor.to_ptr_ref() < end
                && matches!(get_token_for_character_u8((*cursor).deref()), JsonToken::WHITESPACE)
            {
                cursor.inc();
            }
        }
    }

    #[inline(always)]
    pub unsafe fn fast_key_match(&self, key_chars: Ptr<u8>, key_length: u32, cursor: Ptr<u8>) -> bool {
        (key_length as usize) < rt::ptr_diff(self.end, cursor) as usize
            && *cursor.offset(key_length as isize) == b'"'
            && compare_chars_equal(key_chars, cursor, key_length as usize)
    }

    /// Whether {cursor} is at the key in quotes, a colon and the first character
    /// of the value, with nothing in between.
    #[inline(always)]
    pub unsafe fn fast_quoted_key_match(&self, key_chars: Ptr<u8>, key_length: usize, cursor: Ptr<u8>) -> bool {
        rt::ptr_diff(self.end, cursor) as usize > key_length.wrapping_add(3)
            && *cursor.add(0) == b'"'
            && *cursor.add(key_length.wrapping_add(1)) == b'"'
            && *cursor.add(key_length.wrapping_add(2)) == b':'
            && compare_chars_equal(key_chars, cursor.add(1), key_length)
    }

    #[inline(always)]
    pub unsafe fn parse_fast_json_string(&self, cursor: Ptr<LocalCursor<u8>>) -> MaybeHandle<Object> {
        let end = self.end;
        // DCHECK_EQ(*cursor, '"');
        cursor.inc();
        if *cursor.to_ptr_ref() == end {
            cursor.release();
            self.report_unexpected_token(
                JsonToken::ILLEGAL,
                optional_2::from_value(MessageTemplate::JsonParseUnterminatedString),
            );
            return MaybeHandle::new();
        }
        if (*cursor).deref() == b'"' {
            cursor.inc();
            return MaybeHandle::from_handle(self.factory().empty_string());
        }
        // Only 1-byte single-character strings are pre-allocated in the root table;
        // 2-byte characters allocate on the heap and could GC. Unescaped control
        // characters (< 0x20) are invalid in JSON strings.
        if rt::ptr_diff(end, *cursor.to_ptr_ref()) >= 2
            && *(*cursor.to_ptr_ref()).add(1) == b'"'
            && (*cursor).deref() >= 0x20
            && (*cursor).deref() != 92
            && (size_of::<u8>() == 1 || (*cursor).deref() as i32 <= String::MAX_ONE_BYTE_CHAR_CODE)
        {
            let mut c = (*cursor).deref();
            cursor.add_assign(2);
            return MaybeHandle::from_handle(self.factory().lookup_single_character_string_from_code(c as u16));
        }
        let scanned: u32 = {
            // Strings without escapes, if they aren't at the end of the source.
            let tag = rt::room!(Simd<u8, 16>);
            let stride: isize = 16;
            let mask_0x20 = set_u8(tag, 0x20);
            let mask_quote = set_u8(tag, b'"');
            let mask_backslash = set_u8(tag, 92);
            let chars = *cursor.to_ptr_ref();
            let mut c = chars;
            'outer: while c.offset(stride - 1) < end {
                'next: {
                    let input = load_u(tag, c);
                    let special =
                        or_mask128(or_mask128(lt(input, mask_0x20), eq(input, mask_quote)), eq(input, mask_backslash));
                    if all_false(tag, special) {
                        break 'next;
                    }
                    c = c.add(find_known_first_true(tag, special));
                    if *c != b'"' {
                        break 'outer;
                    }
                    let start = rt::ptr_diff(chars, self.chars) as u32;
                    let length = rt::ptr_diff(c, chars) as u32;
                    cursor.assign(c.add(1));
                    rt::object!(SuspendScope<u8>, mut suspend = cursor.suspend());
                    if length >= MAX_INTERNALIZED_STRING_VALUE_LENGTH {
                        let string = self.new_raw_one_byte_string(length);
                        let no_gc = DisallowGarbageCollection::new();
                        // The source may have moved.
                        copy_chars_u8_u8(
                            string.get_chars(no_gc).raw(),
                            self.chars.offset(start as isize).raw(),
                            length as usize,
                        );
                        return MaybeHandle::from_handle(string);
                    }
                    return MaybeHandle::from_handle(self.make_string(
                        Ptr::to(&mut JsonString::with_start(
                            start, length, /* needs_conversion = */ false, /* internalize = */ false,
                            /* has_escape = */ false,
                        )),
                        Handle_2::new(),
                    ));
                }
                c = c.offset(stride);
            }
            rt::ptr_diff(c, chars) as u32
        };
        rt::object!(SuspendScope<u8>, mut suspend = cursor.suspend());
        let str_ = self.scan_json_string(false, scanned);
        if self.isolate.has_exception() {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle(self.make_string(str_.p(), Handle_2::new()))
    }

    #[inline(always)]
    pub unsafe fn parse_fast_json_property_value(&self, cursor: Ptr<LocalCursor<u8>>, key: Ptr<JsonString>) -> bool {
        if *cursor.to_ptr_ref() == self.end || (*cursor).deref() <= b' ' {
            self.skip_whitespace(cursor);
            if *cursor.to_ptr_ref() == self.end {
                cursor.release();
                self.report_unexpected_token(JsonToken::EOS, optional_2::from_nullopt_t(NULLOPT));
                return false;
            }
        }
        let mut value = Handle::<Object>::new();
        match (*cursor).deref() {
            b'"' => {
                if !self.parse_fast_json_string(cursor).to_handle_2(value.p()) {
                    return false;
                }
            }
            b'0' => 'switch: {
                if (*cursor.to_ptr_ref()).add(1) < self.end
                    && !is_json_number_continuation_u8(*(*cursor.to_ptr_ref()).add(1))
                {
                    cursor.inc();
                    value = Handle::<Object>::from_handle_smi(handle(Smi::zero(), self.isolate));
                    break 'switch;
                }
                rt::object!(SuspendScope<u8>, mut suspend = cursor.suspend());
                if !self.parse_general_json_number(self.cursor).to_handle_2(value.p()) {
                    return false;
                }
            }
            b'1' | b'2' | b'3' | b'4' | b'5' | b'6' | b'7' | b'8' | b'9' => 'switch: {
                let num_start = *cursor.to_ptr_ref();
                let mut smi_value = (*cursor).deref() as i32 - b'0' as i32;
                cursor.inc();
                scan_up_to8_more_decimal_digits_u8(cursor.to_ptr_ref(), self.end, smi_value.p());
                if *cursor.to_ptr_ref() < self.end && !is_json_number_continuation_u8((*cursor).deref()) {
                    value = Handle::<Object>::from_handle_smi(handle(Smi::from_int(smi_value), self.isolate));
                    break 'switch;
                }
                rt::object!(SuspendScope<u8>, mut suspend = cursor.suspend());
                if !self.parse_general_json_number(num_start).to_handle_2(value.p()) {
                    return false;
                }
            }
            b'-' => {
                rt::object!(SuspendScope<u8>, mut suspend = cursor.suspend());
                value = self.parse_json_number();
                if self.isolate.has_exception() {
                    return false;
                }
            }
            b't' => {
                if !self.scan_literal_local_cursor::<5>(cursor, Ptr::new(rt::literal(b"true\0"))) {
                    return false;
                }
                value = Handle::<Object>::from_handle(self.factory().true_value());
            }
            b'f' => {
                if !self.scan_literal_local_cursor::<6>(cursor, Ptr::new(rt::literal(b"false\0"))) {
                    return false;
                }
                value = Handle::<Object>::from_handle(self.factory().false_value());
            }
            b'n' => {
                if !self.scan_literal_local_cursor::<5>(cursor, Ptr::new(rt::literal(b"null\0"))) {
                    return false;
                }
                value = Handle::<Object>::from_handle(self.factory().null_value());
            }
            b'{' => {
                rt::object!(SuspendScope<u8>, mut suspend = cursor.suspend());
                self.m().next = JsonToken::LBRACE;
                if !self
                    .parse_json_object::<125, 0, 58, 0, 93, 0, 44, 0, 34, 0>(self.place_of(key), Handle_2::new())
                    .to_handle_2(value.p())
                {
                    return false;
                }
            }
            b'[' => {
                rt::object!(SuspendScope<u8>, mut suspend = cursor.suspend());
                self.m().next = JsonToken::LBRACK;
                if !self
                    .parse_json_array::<125, 0, 58, 0, 93, 0, 44, 0, 34, 0>(self.place_of(key))
                    .to_handle_2(value.p())
                {
                    return false;
                }
            }
            _ => {
                cursor.release();
                self.report_unexpected_character(*self.cursor as u32);
                return false;
            }
        }
        self.property_stack.emplace_back_3::<Ptr<Handle<Object>>, _, _>(key, value.p());
        true
    }

    /// For the JsonMapCache.
    #[inline(always)]
    pub unsafe fn place_of(&self, key: Ptr<JsonString>) -> u32 {
        if key.is_index() || key.length() == 0 {
            return 0;
        }
        let chars = self.chars.offset(key.start() as isize);
        ((*chars.add(0) as u32) << 16)
            .wrapping_add((*chars.offset(key.length().wrapping_sub(1) as isize) as u32) << 8)
            .wrapping_add(key.length())
    }

    #[inline(always)]
    pub unsafe fn hash_object_start(&self, place: u32) -> u32 {
        let max_chars: i32 = 4;
        let mut hash = place;
        // {cursor} is at the quote before the first key.
        let end: Ptr<u8> = if rt::ptr_diff(self.end, self.cursor) > max_chars as isize {
            self.cursor.offset(max_chars as isize).add(1)
        } else {
            self.end
        };
        let mut c = self.cursor.add(1);
        while c < end && *c != b'"' {
            hash = hash.wrapping_mul(31).wrapping_add(*c as u32);
            c = c.add(1);
        }
        hash.wrapping_mul(0x9E3779B1)
    }

    /// Parses a number either as a double or a Smi, trying a fast 1-9 digit Smi
    /// scan first before falling back to `ParseGeneralJsonNumberAsDoubleOrSmi`.
    /// Returns true if it was a double, false if it was a Smi.
    #[inline(always)]
    pub unsafe fn parse_json_number_as_double_or_smi(&self, result_double: Ptr<f64>, result_smi: Ptr<i32>) -> bool {
        let mut cursor = self.cursor;
        let end = self.end;
        let start = cursor;
        let negative = *cursor == b'-';
        if negative {
            cursor = cursor.add(1);
        }
        if cursor < end && *cursor == b'0' {
            // Prefix zero is only allowed if it's the only digit before
            // a decimal point or exponent.
            cursor = cursor.add(1);
            if cursor == end || !is_json_number_continuation_u8(*cursor) {
                self.m().cursor = cursor;
                if negative {
                    *result_double.m() = -0.0;
                    return true;
                }
                *result_smi.m() = 0;
                return false;
            }
        } else if cursor < end && is_decimal_digit(*cursor as u32) {
            // Up to 9 decimal digits (1 initial digit + up to 8 more) always fit in a
            // Smi, whereas 10 digits ( up to 9,999,999,999 ) may overflow both 31-bit
            // and 32-bit Smi range.
            let mut i = *cursor as i32 - b'0' as i32;
            cursor = cursor.add(1);
            scan_up_to8_more_decimal_digits_u8(cursor.p(), end, i.p());
            if cursor == end || !is_json_number_continuation_u8(*cursor) {
                self.m().cursor = cursor;
                *result_smi.m() = if negative { i.wrapping_neg() } else { i };
                return false;
            }
        }
        self.parse_general_json_number_as_double_or_smi(result_double, result_smi, start)
    }

    /// Parses a general JSON number starting at `start` via `fast_float` (and
    /// canonicalizes Smi-representable results such as `1e2` into `*result_smi`).
    /// Returns true if it was a double, false if it was a Smi.
    pub unsafe fn parse_general_json_number_as_double_or_smi(
        &self,
        result_double: Ptr<f64>,
        result_smi: Ptr<i32>,
        start: Ptr<u8>,
    ) -> bool {
        let end = self.end;
        let options = parse_options { format: chars_format_::JSON, decimal_point: b'.' as i8, base: 10 };
        let res = from_chars_advanced_const(start.cast(), end.cast(), result_double, options);
        if res.ec != errc_::INVALID_ARGUMENT {
            let cursor = res.ptr.cast::<u8>();
            if cursor == end
                || ascii_alpha_to_lower(*cursor as u32) != b'e' as i32
                || !self.reparse_json_double_for_error(start)
            {
                self.m().cursor = cursor;
                // DCHECK(!std::isnan(*result_double));
                // The result might still be a smi even if it has a decimal part.
                return !double_to_smi_integer(*result_double, result_smi);
            }
        } else {
            self.reparse_json_double_for_error(start);
            // DCHECK(found_error);
        }
        *result_smi.m() = 0;
        false
    }

    pub unsafe fn reparse_json_double_for_error(&self, start: Ptr<u8>) -> bool {
        let mut cursor = start;
        let end = self.end;
        if *cursor == b'-' {
            cursor = cursor.add(1);
            if cursor == end || !is_decimal_digit(*cursor as u32) {
                self.m().cursor = cursor;
                self.report_unexpected_token(
                    JsonToken::ILLEGAL,
                    optional_2::from_value(MessageTemplate::JsonParseNoNumberAfterMinusSign),
                );
                return true;
            }
        }
        // DCHECK_LT(cursor, end);
        // DCHECK(is_decimal_digit(*cursor));
        if *cursor == b'0' {
            // Prefix zero is only allowed if it's the only digit before a decimal
            // point or exponent. If it's a digit, that's an octal literal which is an
            // error.
            cursor = cursor.add(1);
            if cursor < end && is_decimal_digit(*cursor as u32) {
                self.m().cursor = cursor;
                self.report_unexpected_token(JsonToken::NUMBER, optional_2::from_nullopt_t(NULLOPT));
                return true;
            }
        } else {
            loop {
                cursor = cursor.add(1);
                if !(cursor < end && is_decimal_digit(*cursor as u32)) {
                    break;
                }
            }
        }
        if cursor < end && *cursor == b'.' {
            cursor = cursor.add(1);
            let frac_start = cursor;
            while cursor < end && is_decimal_digit(*cursor as u32) {
                cursor = cursor.add(1);
            }
            if frac_start == cursor {
                self.m().cursor = cursor;
                self.report_unexpected_token(
                    JsonToken::ILLEGAL,
                    optional_2::from_value(MessageTemplate::JsonParseUnterminatedFractionalNumber),
                );
                return true;
            }
        }
        if cursor < end && ascii_alpha_to_lower(*cursor as u32) == b'e' as i32 {
            cursor = cursor.add(1);
            if cursor < end && (*cursor == b'-' || *cursor == b'+') {
                cursor = cursor.add(1);
            }
            let exp_start = cursor;
            while cursor < end && is_decimal_digit(*cursor as u32) {
                cursor = cursor.add(1);
            }
            if exp_start == cursor {
                self.m().cursor = cursor;
                self.report_unexpected_token(
                    JsonToken::ILLEGAL,
                    optional_2::from_value(MessageTemplate::JsonParseExponentPartMissingNumber),
                );
                return true;
            }
            // We only reach here if a valid number with an exponent is immediately
            // followed by another 'e'/'E' (e.g. "1e1e"). The number itself is valid;
            // return false so the outer parser rejects the trailing 'e'.
            // DCHECK_LT(cursor, end);
            // DCHECK_EQ(ascii_alpha_to_lower(*cursor), 'e');
            return false;
        }
        unreachable!()
    }

    pub unsafe fn make_string(&self, string: Ptr<JsonString>, hint: Handle_2<String>) -> Handle_2<String> {
        if string.length() == 0 {
            return Handle_2::from_handle(self.factory().empty_string());
        }
        if string.length() == 1 {
            let mut first_char: u16 = 0;
            if !string.has_escape() {
                first_char = *self.chars.offset(string.start() as isize) as u16;
            } else {
                self.decode_string_ptr_u16(first_char.p(), string.start(), 1);
            }
            return self.factory().lookup_single_character_string_from_code(first_char);
        }
        if !string.has_escape() {
            let mut should_internalize = string.internalize();
            if hint.base.is_null() {
                let cached = ShortStringCache::lookup(
                    self.isolate,
                    Vector::with_data(self.chars.offset(string.start() as isize), string.length() as usize),
                );
                if cached.base.base.base.base.base.has_value() {
                    return Handle_2::from_handle(handle::<_, Handle_2<InternalizedString>>(
                        *cached.value_mut(),
                        self.isolate,
                    ));
                }
            }
            // For non-escaped strings, try to internalize the following candidates:
            // 1. Property keys (string.internalize() is true in that case).
            // 2. Short one-byte strings. If we have a budget for heuristic,
            //    we can consider inserting them. Otherwise, at least try to reuse
            //    existing internalized strings without inserting new ones.
            if !should_internalize && size_of::<u8>() == 1 && string.length() < MAX_INTERNALIZED_STRING_VALUE_LENGTH {
                if self.remaining_heuristic_internalizations > 0 {
                    self.m().remaining_heuristic_internalizations =
                        self.remaining_heuristic_internalizations.wrapping_sub(1);
                    should_internalize = true;
                } else if self.chars_may_relocate {
                    rt::local!(
                        key = SeqOneByteSubStringKey::construct(
                            self.isolate,
                            DirectHandle::from_handle(cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(
                                self.source
                            )),
                            string.start() as i32,
                            string.length() as i32
                        )
                    );
                    let existing = self.isolate.string_table().try_lookup_key(self.isolate, key);
                    if existing.to_bool() {
                        ShortStringCache::add(self.isolate, (*existing.value_mut()).deref());
                        return Handle_2::from_handle(handle::<_, Handle_2<InternalizedString>>(
                            (*existing.value_mut()).deref(),
                            self.isolate,
                        ));
                    }
                } else {
                    let chars = Vector::with_data(self.chars.offset(string.start() as isize), string.length() as usize);
                    rt::local!(key = OneByteStringKey::construct(chars, HashSeed::from_isolate(self.isolate)));
                    let existing = self.isolate.string_table().try_lookup_key(self.isolate, key);
                    if existing.to_bool() {
                        ShortStringCache::add(self.isolate, (*existing.value_mut()).deref());
                        return Handle_2::from_handle(handle::<_, Handle_2<InternalizedString>>(
                            (*existing.value_mut()).deref(),
                            self.isolate,
                        ));
                    }
                }
            }
            if should_internalize {
                if !hint.base.is_null() {
                    let data = Vector::with_data(self.chars.offset(string.start() as isize), string.length() as usize);
                    if matches_(data, DirectHandle::from_handle(hint)) {
                        return hint;
                    }
                }
                let result: Handle_2<String> = if self.chars_may_relocate {
                    self.factory().internalize_sub_string(
                        cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(self.source),
                        string.start(),
                        string.length(),
                    )
                } else {
                    let chars = Vector::with_data(self.chars.offset(string.start() as isize), string.length() as usize);
                    Handle_2::<String>::from_handle(FactoryBase::<Factory>::internalize_string_u8(
                        &*self.factory(),
                        chars,
                    ))
                };
                ShortStringCache::add(self.isolate, cast::<InternalizedString, String, _, _>(result.deref()));
                return result;
            }
        }
        if if size_of::<u8>() == 1 { !string.needs_conversion() as isize } else { string.needs_conversion() as isize }
            != 0
        {
            let intermediate = self.new_raw_one_byte_string(string.length());
            return self.decode_string(string, intermediate, hint);
        }
        let intermediate = self
            .factory()
            .new_raw_two_byte_string(string.length(), AllocationType::Young, AllocationHint::new())
            .to_handle_checked();
        self.decode_string_seq_two_byte_string(string, intermediate, hint)
    }

    pub unsafe fn decode_string_ptr_u8(&self, mut sink: Ptr<u8>, start: u32, mut length: u32) {
        let mut cursor = self.chars.offset(start as isize);
        while length > 0 {
            // Copy everything until the first escape character. {length} counts decoded
            // characters, so the source has at least as many.
            let to_copy = copy_until_backslash_u8(cursor, sink, length);
            length = length.wrapping_sub(to_copy);
            cursor = cursor.offset(to_copy as isize);
            sink = sink.offset(to_copy as isize);
            if length == 0 {
                return;
            }
            cursor = cursor.add(1);
            match get_escape_kind(*CHARACTER_JSON_SCAN_FLAGS.p().cast::<u8>().offset(*cursor as isize)) {
                EscapeKind::Self_ => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = *cursor;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Backspace => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = 8;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Tab => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = 9;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::NewLine => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = b'\n';
                    length = length.wrapping_sub(1);
                }
                EscapeKind::FormFeed => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = 12;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::CarriageReturn => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = 13;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Unicode => {
                    let mut value: u32 = 0;
                    for _ in 0..4i32 {
                        cursor = cursor.add(1);
                        value = value.wrapping_mul(16).wrapping_add(hex_value(*cursor as u32) as u32);
                    }
                    if value <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
                        let v = sink;
                        sink = v.add(1);
                        *v.m() = value as u8;
                        length = length.wrapping_sub(1);
                    } else {
                        sbxcheck_ge!(length, 2);
                        let v = sink;
                        sink = v.add(1);
                        *v.m() = Utf16::lead_surrogate(value) as u8;
                        let v_2 = sink;
                        sink = v_2.add(1);
                        *v_2.m() = Utf16::trail_surrogate(value) as u8;
                        length = length.wrapping_sub(2);
                    }
                }
                EscapeKind::Illegal => {
                    unreachable!();
                }
            }
            cursor = cursor.add(1);
        }
    }

    pub unsafe fn decode_string_ptr_u16(&self, mut sink: Ptr<u16>, start: u32, mut length: u32) {
        let mut cursor = self.chars.offset(start as isize);
        while length > 0 {
            // Copy everything until the first escape character. {length} counts decoded
            // characters, so the source has at least as many.
            let to_copy = copy_until_backslash(cursor, sink, length);
            length = length.wrapping_sub(to_copy);
            cursor = cursor.offset(to_copy as isize);
            sink = sink.offset(to_copy as isize);
            if length == 0 {
                return;
            }
            cursor = cursor.add(1);
            match get_escape_kind(*CHARACTER_JSON_SCAN_FLAGS.p().cast::<u8>().offset(*cursor as isize)) {
                EscapeKind::Self_ => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = *cursor as u16;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Backspace => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = 8;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Tab => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = 9;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::NewLine => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = b'\n' as u16;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::FormFeed => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = 12;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::CarriageReturn => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = 13;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Unicode => {
                    let mut value: u32 = 0;
                    for _ in 0..4i32 {
                        cursor = cursor.add(1);
                        value = value.wrapping_mul(16).wrapping_add(hex_value(*cursor as u32) as u32);
                    }
                    if value <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
                        let v = sink;
                        sink = v.add(1);
                        *v.m() = value as u16;
                        length = length.wrapping_sub(1);
                    } else {
                        sbxcheck_ge!(length, 2);
                        let v = sink;
                        sink = v.add(1);
                        *v.m() = Utf16::lead_surrogate(value);
                        let v_2 = sink;
                        sink = v_2.add(1);
                        *v_2.m() = Utf16::trail_surrogate(value);
                        length = length.wrapping_sub(2);
                    }
                }
                EscapeKind::Illegal => {
                    unreachable!();
                }
            }
            cursor = cursor.add(1);
        }
    }

    /// A JSON string (production JSONString) is subset of valid JavaScript string
    /// literals. The string must only be double-quoted (not single-quoted), and
    /// the only allowed backslash-escapes are ", /, \, b, f, n, r, t and
    /// four-digit hex escapes (uXXXX). Any other use of backslashes is invalid.
    /// The first {scanned} characters are known to be ordinary one-byte ones.
    pub unsafe fn scan_json_string(&self, needs_internalization: bool, scanned: u32) -> JsonString {
        let start = self.position();
        let mut offset = start;
        // DCHECK(sizeof(Char) == 1 || scanned == 0);
        self.m().cursor = self.cursor.offset(scanned as isize);
        let mut has_escape = false;
        let mut bits: u32 = 0;
        // SIMD constants for string scanning, hoisted out of the loop.
        let tag = rt::room!(Simd<u8, 16>);
        let stride: usize = 16;
        let mask_0x20 = set_u8(tag, 0x20);
        let mask_quote = set_u8(tag, b'"');
        let mask_backslash = set_u8(tag, 92);
        loop {
            // For one-byte strings, or two-byte strings already known to contain a
            // non-Latin1 character (bits > 0xff), scan for '"', '\', or control chars.
            if size_of::<u8>() == 1 || bits > Latin1::MAX_CHAR as u32 {
                'outer: while self.cursor.add(stride - 1) < self.end {
                    'next: {
                        let input = load_u(tag, self.cursor);
                        // TODO(floitsch): use operators for the comparisons when they are
                        // available on RISC-V.
                        let result = or_mask128(
                            or_mask128(lt(input, mask_0x20), eq(input, mask_quote)),
                            eq(input, mask_backslash),
                        );
                        if all_false(tag, result) {
                            break 'next;
                        }
                        self.m().cursor = self.cursor.add(find_known_first_true(tag, result));
                        break 'outer;
                    }
                    self.m().cursor = self.cursor.add(stride);
                }
            }
            // Scalar fallback for remaining tail characters after the last full SIMD
            // block. When the SIMD loop found a match, *cursor is already a special
            // character and this immediately breaks.
            while self.cursor < self.end {
                let c = *self.cursor;
                if may_terminate_json_string(*CHARACTER_JSON_SCAN_FLAGS.p().cast::<u8>().offset(c as isize)) {
                    break;
                }
                self.m().cursor = self.cursor.add(1);
            }
            if self.is_at_end() {
                self.report_unexpected_token(
                    JsonToken::ILLEGAL,
                    optional_2::from_value(MessageTemplate::JsonParseUnterminatedString),
                );
                break;
            }
            if *self.cursor == b'"' {
                let end = self.position();
                self.advance();
                let length = end.wrapping_sub(offset);
                let convert: bool =
                    if size_of::<u8>() == 1 { bits > Latin1::MAX_CHAR as u32 } else { bits <= Latin1::MAX_CHAR as u32 };
                return JsonString::with_start(start, length, convert, needs_internalization, has_escape);
            }
            if *self.cursor == 92 {
                has_escape = true;
                let c = self.next_character();
                if !is_in_range_u32_i32(c, 0, Latin1::MAX_CHAR as i32) {
                    self.report_unexpected_character(c);
                    break;
                }
                match get_escape_kind(*CHARACTER_JSON_SCAN_FLAGS.p().cast::<u8>().offset(c as isize)) {
                    EscapeKind::Self_
                    | EscapeKind::Backspace
                    | EscapeKind::Tab
                    | EscapeKind::NewLine
                    | EscapeKind::FormFeed
                    | EscapeKind::CarriageReturn => {
                        offset = offset.wrapping_add(1);
                    }
                    EscapeKind::Unicode => {
                        let value = self.scan_unicode_character();
                        if value == INVALID_UNICODE_CHARACTER {
                            self.report_unexpected_token(
                                JsonToken::ILLEGAL,
                                optional_2::from_value(MessageTemplate::JsonParseBadUnicodeEscape),
                            );
                            return JsonString::new();
                        }
                        bits |= value;
                        // \uXXXX results in either 1 or 2 Utf16 characters, depending on
                        // whether the decoded value requires a surrogate pair.
                        offset = offset.wrapping_add((5 - (value > Utf16::MAX_NON_SURROGATE_CHAR_CODE) as i32) as u32);
                    }
                    EscapeKind::Illegal => {
                        self.report_unexpected_token(
                            JsonToken::ILLEGAL,
                            optional_2::from_value(MessageTemplate::JsonParseBadEscapedCharacter),
                        );
                        return JsonString::new();
                    }
                }
                self.advance();
                continue;
            }
            // DCHECK_LT(*cursor, 0x20);
            self.report_unexpected_token(
                JsonToken::ILLEGAL,
                optional_2::from_value(MessageTemplate::JsonParseBadControlCharacter),
            );
            break;
        }
        JsonString::new()
    }
}

impl JsonParser<u16> {
    #[inline]
    pub unsafe fn current_character(&self) -> u32 {
        if self.is_at_end() {
            return END_OF_STRING;
        }
        *self.cursor as u32
    }

    pub const MIN_ORIGINAL_SOURCE_LENGTH_FOR_CONTEXT: i32 = MAX_CONTEXT_CHARACTERS * 2 + 1;

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn update_pointers_callback_plain(p0: *mut rt::c_void) { Self::update_pointers_callback(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn update_pointers(&self) {
        let no_gc = DisallowGarbageCollection::new();
        let chars = cast::<SeqTwoByteString, String, _, Handle_2<SeqTwoByteString>>(self.source).get_chars(no_gc);
        if self.chars != chars {
            let position = rt::ptr_diff(self.cursor, self.chars) as usize;
            let length = rt::ptr_diff(self.end, self.chars) as usize;
            self.m().chars = chars;
            self.m().cursor = self.chars.add(position);
            self.m().end = self.chars.add(length);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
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
        // DCHECK_IMPLIES(v8_flags.shared_string_table && !v8_flags.fuzzing, isolate->is_shared_space_isolate());
        if StringShape::new(self.source.deref()).is_external() {
            self.m().chars =
                cast::<ExternalTwoByteString, String, _, Tagged<ExternalTwoByteString>>(self.source.deref())
                    .get_chars();
            self.m().chars_may_relocate = false;
        } else {
            let no_gc = DisallowGarbageCollection::new();
            isolate.main_thread_local_heap().add_gc_epilogue_callback(
                Some(Self::update_pointers_callback_plain),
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

    pub unsafe fn get_error_message_with_ellipses(
        &self,
        arg: Ptr<DirectHandle<Object, Handle<Object>>>,
        arg2: Ptr<DirectHandle<Object, Handle<Object>>>,
        pos: i32,
    ) -> MessageTemplate {
        let mut message = MessageTemplate::None;
        let factory = self.factory();
        *arg.m() = DirectHandle::from_handle_string(factory.lookup_single_character_string_from_code(*self.cursor));
        let origin_source_length = self.original_source.length() as i32;
        // Only provide context for strings with at least
        // MIN_ORIGINAL_SOURCE_LENGTH_FOR_CONTEXT characters in length.
        if origin_source_length >= Self::MIN_ORIGINAL_SOURCE_LENGTH_FOR_CONTEXT {
            let mut substring_start: i32 = 0;
            let mut substring_end = origin_source_length;
            if pos < MAX_CONTEXT_CHARACTERS {
                message = MessageTemplate::JsonParseUnexpectedTokenStartStringWithContext;
                // Output the string followed by ellipses.
                substring_end = pos + MAX_CONTEXT_CHARACTERS;
            } else if pos >= MAX_CONTEXT_CHARACTERS && pos < origin_source_length - MAX_CONTEXT_CHARACTERS {
                message = MessageTemplate::JsonParseUnexpectedTokenSurroundStringWithContext;
                // Add context before and after position of bad token surrounded by
                // ellipses.
                substring_start = pos - MAX_CONTEXT_CHARACTERS;
                substring_end = pos + MAX_CONTEXT_CHARACTERS;
            } else {
                message = MessageTemplate::JsonParseUnexpectedTokenEndStringWithContext;
                // Add ellipses followed by some context before bad token.
                substring_start = pos - MAX_CONTEXT_CHARACTERS;
            }
            *arg2.m() = DirectHandle::from_handle_string(factory.new_sub_string_handle(
                self.original_source,
                substring_start as u32,
                substring_end as u32,
            ));
        } else {
            *arg2.m() = DirectHandle::from_handle_string(self.original_source);
            // Output the entire string without ellipses but provide the token which
            // was unexpected.
            message = MessageTemplate::JsonParseUnexpectedTokenShortString;
        }
        message
    }

    pub unsafe fn calculate_file_location(
        &self,
        line: Ptr<DirectHandle<Object, Handle<Object>>>,
        column: Ptr<DirectHandle<Object, Handle<Object>>>,
    ) {
        // JSON allows only \r and \n as line terminators.
        // (See https://www.json.org/json-en.html - "whitespace")
        let mut line_number: i32 = 1;
        let start = self.chars.offset(if is_sliced_string_heap_object(self.original_source.deref().base) {
            (*cast::<SlicedString, String, _, Tagged<SlicedString>>(self.original_source.deref()).arrow()).offset()
        } else {
            0i32
        } as isize);
        let mut last_line_break = start;
        let mut cursor = start;
        let end = self.cursor; // cursor points to the position of the error.
        while cursor < end {
            if *cursor == 13 && cursor < end.sub(1) && *cursor.add(1) == b'\n' as u16 {
                // \r\n counts as a single line terminator, as of
                // https://tc39.es/ecma262/#sec-line-terminators. JSON itself does not
                // have a notion of lines or line terminators.
                cursor = cursor.add(1);
            }
            if *cursor == 13 || *cursor == b'\n' as u16 {
                line_number = line_number.wrapping_add(1);
                last_line_break = cursor.add(1);
            }
            cursor = cursor.add(1);
        }
        let column_number: i32 = 1i32.wrapping_add(rt::ptr_diff(cursor, last_line_break) as i32);
        *line.m() =
            DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::from_int(line_number), self.isolate()));
        *column.m() =
            DirectHandle::from_direct_handle_smi(direct_handle_tagged(Smi::from_int(column_number), self.isolate()));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(&self) {
        if self.chars_may_relocate {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
            self.isolate()
                .main_thread_local_heap()
                .remove_gc_epilogue_callback(Some(Self::update_pointers_callback_plain), self.p().cast());
        } else {
            // Check that the string shape hasn't changed. Otherwise our GC hooks are
            // broken.
        }
        self.smi_elements.destroy();
        self.double_elements.destroy();
        self.property_stack.destroy();
        self.element_stack.destroy();
    }

    pub unsafe fn scan_json_property_key(&self, cont: Ptr<JsonContinuation<u16>>) -> JsonString {
        let start = self.cursor;
        let mut first = self.current_character();
        if first == 92 && self.next_character() == b'u' as u32 {
            first = self.scan_unicode_character();
        }
        if is_decimal_digit(first) {
            if first == b'0' as u32 {
                if self.next_character() == b'"' as u32 {
                    self.advance();
                    // Record element information.
                    cont.m().elements = cont.elements.wrapping_add(1);
                    // DCHECK_LE(0, cont->max_index);
                    return JsonString::with_index(0);
                }
            } else {
                let mut index = first.wrapping_sub(b'0' as u32);
                loop {
                    self.m().cursor = find_if_3(self.cursor.add(1), self.end, {
                        let index = index.p();
                        move |c: u16| !is_decimal_digit(c as u32) || !try_add_array_index_char_u16(index, c)
                    });
                    if self.current_character() == b'"' as u32 {
                        self.advance();
                        // Record element information.
                        cont.m().elements = cont.elements.wrapping_add(1);
                        cont.m().max_index = cont.max_index.max(index);
                        return JsonString::with_index(index);
                    }
                    if self.current_character() == 92 && self.next_character() == b'u' as u32 {
                        let c = self.scan_unicode_character();
                        if is_decimal_digit(c) && try_add_array_index_char_u32(index.p(), c) {
                            continue;
                        }
                    }
                    break;
                }
            }
        }
        // Reset cursor to start if the key is not an index.
        self.m().cursor = start;
        self.scan_json_string(true, 0)
    }

    #[inline(always)]
    pub unsafe fn skip_whitespace(&self, cursor: Ptr<LocalCursor<u16>>) {
        let end = self.end;
        if *cursor.to_ptr_ref() < end && (*cursor).deref() <= b' ' as u16 {
            while *cursor.to_ptr_ref() < end
                && matches!(get_token_for_character_u16((*cursor).deref()), JsonToken::WHITESPACE)
            {
                cursor.inc();
            }
        }
    }

    #[inline(always)]
    pub unsafe fn fast_key_match(&self, key_chars: Ptr<u8>, key_length: u32, cursor: Ptr<u16>) -> bool {
        (key_length as usize) < rt::ptr_diff(self.end, cursor) as usize
            && *cursor.offset(key_length as isize) == b'"' as u16
            && compare_chars_equal(key_chars, cursor, key_length as usize)
    }

    #[inline(always)]
    pub unsafe fn fast_quoted_key_match(&self, key_chars: Ptr<u8>, key_length: usize, cursor: Ptr<u16>) -> bool {
        rt::ptr_diff(self.end, cursor) as usize > key_length.wrapping_add(3)
            && *cursor.add(0) == b'"' as u16
            && *cursor.add(key_length.wrapping_add(1)) == b'"' as u16
            && *cursor.add(key_length.wrapping_add(2)) == b':' as u16
            && compare_chars_equal(key_chars, cursor.add(1), key_length)
    }

    #[inline(always)]
    pub unsafe fn parse_fast_json_string(&self, cursor: Ptr<LocalCursor<u16>>) -> MaybeHandle<Object> {
        let end = self.end;
        // DCHECK_EQ(*cursor, '"');
        cursor.inc();
        if *cursor.to_ptr_ref() == end {
            cursor.release();
            self.report_unexpected_token(
                JsonToken::ILLEGAL,
                optional_2::from_value(MessageTemplate::JsonParseUnterminatedString),
            );
            return MaybeHandle::new();
        }
        if (*cursor).deref() == b'"' as u16 {
            cursor.inc();
            return MaybeHandle::from_handle(self.factory().empty_string());
        }
        // Only 1-byte single-character strings are pre-allocated in the root table;
        // 2-byte characters allocate on the heap and could GC. Unescaped control
        // characters (< 0x20) are invalid in JSON strings.
        if rt::ptr_diff(end, *cursor.to_ptr_ref()) >= 2
            && *(*cursor.to_ptr_ref()).add(1) == b'"' as u16
            && (*cursor).deref() >= 0x20
            && (*cursor).deref() != 92
            && (size_of::<u16>() == 1 || (*cursor).deref() as i32 <= String::MAX_ONE_BYTE_CHAR_CODE)
        {
            let c = (*cursor).deref();
            cursor.add_assign(2);
            return MaybeHandle::from_handle(self.factory().lookup_single_character_string_from_code(c));
        }
        let scanned: u32 = 0;
        rt::object!(SuspendScope<u16>, mut suspend = cursor.suspend());
        let str_ = self.scan_json_string(false, scanned);
        if self.isolate.has_exception() {
            return MaybeHandle::new();
        }
        MaybeHandle::from_handle(self.make_string(str_.p(), Handle_2::new()))
    }

    #[inline(always)]
    pub unsafe fn parse_fast_json_property_value(&self, cursor: Ptr<LocalCursor<u16>>, key: Ptr<JsonString>) -> bool {
        if *cursor.to_ptr_ref() == self.end || (*cursor).deref() <= b' ' as u16 {
            self.skip_whitespace(cursor);
            if *cursor.to_ptr_ref() == self.end {
                cursor.release();
                self.report_unexpected_token(JsonToken::EOS, optional_2::from_nullopt_t(NULLOPT));
                return false;
            }
        }
        let mut value = Handle::<Object>::new();
        match (*cursor).deref() {
            34 /* '"' */ => {
                if !self.parse_fast_json_string(cursor).to_handle_2(value.p()) {
                    return false;
                }
            }
            48 /* '0' */ => 'switch: {
                if (*cursor.to_ptr_ref()).add(1) < self.end && !is_json_number_continuation_u16(*(*cursor.to_ptr_ref()).add(1)) {
                    cursor.inc();
                    value = Handle::<Object>::from_handle_smi(handle(Smi::zero(), self.isolate));
                    break 'switch;
                }
                rt::object!(SuspendScope<u16>, mut suspend = cursor.suspend());
                if !self.parse_general_json_number(self.cursor).to_handle_2(value.p()) {
                    return false;
                }
            }
            49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ => 'switch: {
                let num_start = *cursor.to_ptr_ref();
                let mut smi_value = (*cursor).deref() as i32 - b'0' as i32;
                cursor.inc();
                scan_up_to8_more_decimal_digits_u16(cursor.to_ptr_ref(), self.end, smi_value.p());
                if *cursor.to_ptr_ref() < self.end && !is_json_number_continuation_u16((*cursor).deref()) {
                    value = Handle::<Object>::from_handle_smi(handle(Smi::from_int(smi_value), self.isolate));
                    break 'switch;
                }
                rt::object!(SuspendScope<u16>, mut suspend = cursor.suspend());
                if !self.parse_general_json_number(num_start).to_handle_2(value.p()) {
                    return false;
                }
            }
            45 /* '-' */ => {
                rt::object!(SuspendScope<u16>, mut suspend = cursor.suspend());
                value = self.parse_json_number();
                if self.isolate.has_exception() {
                    return false;
                }
            }
            116 /* 't' */ => {
                if !self.scan_literal_local_cursor::<5>(cursor, Ptr::new(rt::literal(b"true\0"))) {
                    return false;
                }
                value = Handle::<Object>::from_handle(self.factory().true_value());
            }
            102 /* 'f' */ => {
                if !self.scan_literal_local_cursor::<6>(cursor, Ptr::new(rt::literal(b"false\0"))) {
                    return false;
                }
                value = Handle::<Object>::from_handle(self.factory().false_value());
            }
            110 /* 'n' */ => {
                if !self.scan_literal_local_cursor::<5>(cursor, Ptr::new(rt::literal(b"null\0"))) {
                    return false;
                }
                value = Handle::<Object>::from_handle(self.factory().null_value());
            }
            123 /* '{' */ => {
                rt::object!(SuspendScope<u16>, mut suspend = cursor.suspend());
                self.m().next = JsonToken::LBRACE;
                if !self.parse_json_object::<0, 125, 0, 58, 0, 93, 0, 44, 0, 34>(self.place_of(key), Handle_2::new()).to_handle_2(value.p()) {
                    return false;
                }
            }
            91 /* '[' */ => {
                rt::object!(SuspendScope<u16>, mut suspend = cursor.suspend());
                self.m().next = JsonToken::LBRACK;
                if !self.parse_json_array::<0, 125, 0, 58, 0, 93, 0, 44, 0, 34>(self.place_of(key)).to_handle_2(value.p()) {
                    return false;
                }
            }
            _ => {
                cursor.release();
                self.report_unexpected_character(*self.cursor as u32);
                return false;
            }
        }
        self.property_stack.emplace_back_3::<Ptr<Handle<Object>>, _, _>(key, value.p());
        true
    }

    #[inline(always)]
    pub unsafe fn place_of(&self, key: Ptr<JsonString>) -> u32 {
        if key.is_index() || key.length() == 0 {
            return 0;
        }
        let chars = self.chars.offset(key.start() as isize);
        ((*chars.add(0) as u32) << 16)
            .wrapping_add((*chars.offset(key.length().wrapping_sub(1) as isize) as u32) << 8)
            .wrapping_add(key.length())
    }

    #[inline(always)]
    pub unsafe fn hash_object_start(&self, place: u32) -> u32 {
        let max_chars: i32 = 4;
        let mut hash = place;
        // {cursor} is at the quote before the first key.
        let end: Ptr<u16> = if rt::ptr_diff(self.end, self.cursor) > max_chars as isize {
            self.cursor.offset(max_chars as isize).add(1)
        } else {
            self.end
        };
        let mut c = self.cursor.add(1);
        while c < end && *c != b'"' as u16 {
            hash = hash.wrapping_mul(31).wrapping_add(*c as u32);
            c = c.add(1);
        }
        hash.wrapping_mul(0x9E3779B1)
    }

    #[inline(always)]
    pub unsafe fn parse_json_number_as_double_or_smi(&self, result_double: Ptr<f64>, result_smi: Ptr<i32>) -> bool {
        let mut cursor = self.cursor;
        let end = self.end;
        let start = cursor;
        let negative = *cursor == b'-' as u16;
        if negative {
            cursor = cursor.add(1);
        }
        if cursor < end && *cursor == b'0' as u16 {
            // Prefix zero is only allowed if it's the only digit before
            // a decimal point or exponent.
            cursor = cursor.add(1);
            if cursor == end || !is_json_number_continuation_u16(*cursor) {
                self.m().cursor = cursor;
                if negative {
                    *result_double.m() = -0.0;
                    return true;
                }
                *result_smi.m() = 0;
                return false;
            }
        } else if cursor < end && is_decimal_digit(*cursor as u32) {
            // Up to 9 decimal digits (1 initial digit + up to 8 more) always fit in a
            // Smi, whereas 10 digits ( up to 9,999,999,999 ) may overflow both 31-bit
            // and 32-bit Smi range.
            let mut i = *cursor as i32 - b'0' as i32;
            cursor = cursor.add(1);
            scan_up_to8_more_decimal_digits_u16(cursor.p(), end, i.p());
            if cursor == end || !is_json_number_continuation_u16(*cursor) {
                self.m().cursor = cursor;
                *result_smi.m() = if negative { i.wrapping_neg() } else { i };
                return false;
            }
        }
        self.parse_general_json_number_as_double_or_smi(result_double, result_smi, start)
    }

    pub unsafe fn parse_general_json_number_as_double_or_smi(
        &self,
        result_double: Ptr<f64>,
        result_smi: Ptr<i32>,
        start: Ptr<u16>,
    ) -> bool {
        let end = self.end;
        let options = parse_options_t::<u16> { format: chars_format_::JSON, decimal_point: b'.' as u16, base: 10 };
        let res = from_chars_advanced_const(start, end, result_double, options);
        if res.ec != errc_::INVALID_ARGUMENT {
            let cursor = res.ptr;
            if cursor == end
                || ascii_alpha_to_lower(*cursor as u32) != b'e' as i32
                || !self.reparse_json_double_for_error(start)
            {
                self.m().cursor = cursor;
                // DCHECK(!std::isnan(*result_double));
                // The result might still be a smi even if it has a decimal part.
                return !double_to_smi_integer(*result_double, result_smi);
            }
        } else {
            self.reparse_json_double_for_error(start);
            // DCHECK(found_error);
        }
        *result_smi.m() = 0;
        false
    }

    pub unsafe fn reparse_json_double_for_error(&self, start: Ptr<u16>) -> bool {
        let mut cursor = start;
        let end = self.end;
        if *cursor == b'-' as u16 {
            cursor = cursor.add(1);
            if cursor == end || !is_decimal_digit(*cursor as u32) {
                self.m().cursor = cursor;
                self.report_unexpected_token(
                    JsonToken::ILLEGAL,
                    optional_2::from_value(MessageTemplate::JsonParseNoNumberAfterMinusSign),
                );
                return true;
            }
        }
        // DCHECK_LT(cursor, end);
        // DCHECK(is_decimal_digit(*cursor));
        if *cursor == b'0' as u16 {
            // Prefix zero is only allowed if it's the only digit before a decimal
            // point or exponent. If it's a digit, that's an octal literal which is an
            // error.
            cursor = cursor.add(1);
            if cursor < end && is_decimal_digit(*cursor as u32) {
                self.m().cursor = cursor;
                self.report_unexpected_token(JsonToken::NUMBER, optional_2::from_nullopt_t(NULLOPT));
                return true;
            }
        } else {
            loop {
                cursor = cursor.add(1);
                if !(cursor < end && is_decimal_digit(*cursor as u32)) {
                    break;
                }
            }
        }
        if cursor < end && *cursor == b'.' as u16 {
            cursor = cursor.add(1);
            let frac_start = cursor;
            while cursor < end && is_decimal_digit(*cursor as u32) {
                cursor = cursor.add(1);
            }
            if frac_start == cursor {
                self.m().cursor = cursor;
                self.report_unexpected_token(
                    JsonToken::ILLEGAL,
                    optional_2::from_value(MessageTemplate::JsonParseUnterminatedFractionalNumber),
                );
                return true;
            }
        }
        if cursor < end && ascii_alpha_to_lower(*cursor as u32) == b'e' as i32 {
            cursor = cursor.add(1);
            if cursor < end && (*cursor == b'-' as u16 || *cursor == b'+' as u16) {
                cursor = cursor.add(1);
            }
            let exp_start = cursor;
            while cursor < end && is_decimal_digit(*cursor as u32) {
                cursor = cursor.add(1);
            }
            if exp_start == cursor {
                self.m().cursor = cursor;
                self.report_unexpected_token(
                    JsonToken::ILLEGAL,
                    optional_2::from_value(MessageTemplate::JsonParseExponentPartMissingNumber),
                );
                return true;
            }
            // We only reach here if a valid number with an exponent is immediately
            // followed by another 'e'/'E' (e.g. "1e1e"). The number itself is valid;
            // return false so the outer parser rejects the trailing 'e'.
            // DCHECK_LT(cursor, end);
            // DCHECK_EQ(ascii_alpha_to_lower(*cursor), 'e');
            return false;
        }
        unreachable!()
    }

    pub unsafe fn make_string(&self, string: Ptr<JsonString>, hint: Handle_2<String>) -> Handle_2<String> {
        if string.length() == 0 {
            return Handle_2::from_handle(self.factory().empty_string());
        }
        if string.length() == 1 {
            let mut first_char: u16 = 0;
            if !string.has_escape() {
                first_char = *self.chars.offset(string.start() as isize);
            } else {
                self.decode_string_ptr_u16(first_char.p(), string.start(), 1);
            }
            return self.factory().lookup_single_character_string_from_code(first_char);
        }
        if !string.has_escape() {
            let mut should_internalize = string.internalize();
            // For non-escaped strings, try to internalize the following candidates:
            // 1. Property keys (string.internalize() is true in that case).
            // 2. Short one-byte strings. If we have a budget for heuristic,
            //    we can consider inserting them. Otherwise, at least try to reuse
            //    existing internalized strings without inserting new ones.
            if !should_internalize && size_of::<u16>() == 1 && string.length() < MAX_INTERNALIZED_STRING_VALUE_LENGTH {
                if self.remaining_heuristic_internalizations > 0 {
                    self.m().remaining_heuristic_internalizations =
                        self.remaining_heuristic_internalizations.wrapping_sub(1);
                    should_internalize = true;
                } else if self.chars_may_relocate {
                    rt::local!(
                        key = SeqOneByteSubStringKey::construct(
                            self.isolate,
                            DirectHandle::from_handle(cast::<SeqOneByteString, String, _, Handle_2<SeqOneByteString>>(
                                self.source
                            )),
                            string.start() as i32,
                            string.length() as i32
                        )
                    );
                    let existing = self.isolate.string_table().try_lookup_key(self.isolate, key);
                    if existing.to_bool() {
                        ShortStringCache::add(self.isolate, (*existing.value_mut()).deref());
                        return Handle_2::from_handle(handle::<_, Handle_2<InternalizedString>>(
                            (*existing.value_mut()).deref(),
                            self.isolate,
                        ));
                    }
                } else {
                    let chars = Vector::with_data(self.chars.offset(string.start() as isize), string.length() as usize);
                    rt::local!(key = TwoByteStringKey::construct(chars, HashSeed::from_isolate(self.isolate)));
                    let existing = self.isolate.string_table().try_lookup_key(self.isolate, key);
                    if existing.to_bool() {
                        ShortStringCache::add(self.isolate, (*existing.value_mut()).deref());
                        return Handle_2::from_handle(handle::<_, Handle_2<InternalizedString>>(
                            (*existing.value_mut()).deref(),
                            self.isolate,
                        ));
                    }
                }
            }
            if should_internalize {
                if !hint.base.is_null() {
                    let data = Vector::with_data(self.chars.offset(string.start() as isize), string.length() as usize);
                    if matches_(data, DirectHandle::from_handle(hint)) {
                        return hint;
                    }
                }
                let result: Handle_2<String> = if self.chars_may_relocate {
                    self.factory().internalize_sub_string(
                        cast::<SeqTwoByteString, String, _, Handle_2<SeqTwoByteString>>(self.source),
                        string.start(),
                        string.length(),
                    )
                } else {
                    let chars = Vector::with_data(self.chars.offset(string.start() as isize), string.length() as usize);
                    Handle_2::<String>::from_handle(FactoryBase::<Factory>::internalize_string_u16(
                        &*self.factory(),
                        chars,
                    ))
                };
                ShortStringCache::add(self.isolate, cast::<InternalizedString, String, _, _>(result.deref()));
                return result;
            }
        }
        if if size_of::<u16>() == 1 { !string.needs_conversion() as isize } else { string.needs_conversion() as isize }
            != 0
        {
            let intermediate = self.new_raw_one_byte_string(string.length());
            return self.decode_string(string, intermediate, hint);
        }
        let intermediate = self
            .factory()
            .new_raw_two_byte_string(string.length(), AllocationType::Young, AllocationHint::new())
            .to_handle_checked();
        self.decode_string_seq_two_byte_string(string, intermediate, hint)
    }

    pub unsafe fn decode_string_ptr_u8(&self, mut sink: Ptr<u8>, start: u32, mut length: u32) {
        let mut cursor = self.chars.offset(start as isize);
        while length > 0 {
            // Copy everything until the first escape character. {length} counts decoded
            // characters, so the source has at least as many.
            let to_copy = copy_until_backslash(cursor, sink, length);
            length = length.wrapping_sub(to_copy);
            cursor = cursor.offset(to_copy as isize);
            sink = sink.offset(to_copy as isize);
            if length == 0 {
                return;
            }
            cursor = cursor.add(1);
            match get_escape_kind(*CHARACTER_JSON_SCAN_FLAGS.p().cast::<u8>().offset(*cursor as isize)) {
                EscapeKind::Self_ => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = *cursor as u8;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Backspace => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = 8;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Tab => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = 9;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::NewLine => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = b'\n';
                    length = length.wrapping_sub(1);
                }
                EscapeKind::FormFeed => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = 12;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::CarriageReturn => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = 13;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Unicode => {
                    let mut value: u32 = 0;
                    for _ in 0..4i32 {
                        cursor = cursor.add(1);
                        value = value.wrapping_mul(16).wrapping_add(hex_value(*cursor as u32) as u32);
                    }
                    if value <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
                        let v = sink;
                        sink = v.add(1);
                        *v.m() = value as u8;
                        length = length.wrapping_sub(1);
                    } else {
                        sbxcheck_ge!(length, 2);
                        let v = sink;
                        sink = v.add(1);
                        *v.m() = Utf16::lead_surrogate(value) as u8;
                        let v_2 = sink;
                        sink = v_2.add(1);
                        *v_2.m() = Utf16::trail_surrogate(value) as u8;
                        length = length.wrapping_sub(2);
                    }
                }
                EscapeKind::Illegal => {
                    unreachable!();
                }
            }
            cursor = cursor.add(1);
        }
    }

    pub unsafe fn decode_string_ptr_u16(&self, mut sink: Ptr<u16>, start: u32, mut length: u32) {
        let mut cursor = self.chars.offset(start as isize);
        while length > 0 {
            // Copy everything until the first escape character. {length} counts decoded
            // characters, so the source has at least as many.
            let to_copy = copy_until_backslash_u16(cursor, sink, length);
            length = length.wrapping_sub(to_copy);
            cursor = cursor.offset(to_copy as isize);
            sink = sink.offset(to_copy as isize);
            if length == 0 {
                return;
            }
            cursor = cursor.add(1);
            match get_escape_kind(*CHARACTER_JSON_SCAN_FLAGS.p().cast::<u8>().offset(*cursor as isize)) {
                EscapeKind::Self_ => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = *cursor;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Backspace => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = 8;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Tab => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = 9;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::NewLine => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = b'\n' as u16;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::FormFeed => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = 12;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::CarriageReturn => {
                    let v = sink;
                    sink = v.add(1);
                    *v.m() = 13;
                    length = length.wrapping_sub(1);
                }
                EscapeKind::Unicode => {
                    let mut value: u32 = 0;
                    for _ in 0..4i32 {
                        cursor = cursor.add(1);
                        value = value.wrapping_mul(16).wrapping_add(hex_value(*cursor as u32) as u32);
                    }
                    if value <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
                        let v = sink;
                        sink = v.add(1);
                        *v.m() = value as u16;
                        length = length.wrapping_sub(1);
                    } else {
                        sbxcheck_ge!(length, 2);
                        let v = sink;
                        sink = v.add(1);
                        *v.m() = Utf16::lead_surrogate(value);
                        let v_2 = sink;
                        sink = v_2.add(1);
                        *v_2.m() = Utf16::trail_surrogate(value);
                        length = length.wrapping_sub(2);
                    }
                }
                EscapeKind::Illegal => {
                    unreachable!();
                }
            }
            cursor = cursor.add(1);
        }
    }

    pub unsafe fn scan_json_string(&self, needs_internalization: bool, scanned: u32) -> JsonString {
        let start = self.position();
        let mut offset = start;
        // DCHECK(sizeof(Char) == 1 || scanned == 0);
        self.m().cursor = self.cursor.offset(scanned as isize);
        let mut has_escape = false;
        let mut bits: u32 = 0;
        // SIMD constants for string scanning, hoisted out of the loop.
        let tag = rt::room!(Simd<u16, 8>);
        let stride: usize = 8;
        let mask_0x20 = set_u16(tag, 0x20);
        let mask_quote = set_u16(tag, b'"' as u16);
        let mask_backslash = set_u16(tag, 92);
        let mask_0xff = set_u16(tag, Latin1::MAX_CHAR);
        loop {
            // While all characters seen so far are Latin1 (<= 0xff), also check for
            // characters > 0xff so `bits` tracks whether the string can be one-byte
            // converted.
            if bits <= Latin1::MAX_CHAR as u32 {
                'outer: while self.cursor.add(stride - 1) < self.end {
                    'next: {
                        let input = load_u(tag, self.cursor);
                        // TODO(floitsch): use operators for the comparisons when they are
                        // available on RISC-V.
                        let result = or_mask128(
                            or_mask128(lt(input, mask_0x20), eq(input, mask_quote)),
                            or_mask128(eq(input, mask_backslash), gt(input, mask_0xff)),
                        );
                        if all_false(tag, result) {
                            break 'next;
                        }
                        self.m().cursor = self.cursor.add(find_known_first_true(tag, result));
                        break 'outer;
                    }
                    self.m().cursor = self.cursor.add(stride);
                }
                if self.cursor < self.end && *self.cursor > Latin1::MAX_CHAR {
                    bits |= *self.cursor as u32;
                    self.m().cursor = self.cursor.add(1);
                }
            }
            // For one-byte strings, or two-byte strings already known to contain a
            // non-Latin1 character (bits > 0xff), scan for '"', '\', or control chars.
            if size_of::<u16>() == 1 || bits > Latin1::MAX_CHAR as u32 {
                'outer: while self.cursor.add(stride - 1) < self.end {
                    'next: {
                        let input = load_u(tag, self.cursor);
                        // TODO(floitsch): use operators for the comparisons when they are
                        // available on RISC-V.
                        let result = or_mask128(
                            or_mask128(lt(input, mask_0x20), eq(input, mask_quote)),
                            eq(input, mask_backslash),
                        );
                        if all_false(tag, result) {
                            break 'next;
                        }
                        self.m().cursor = self.cursor.add(find_known_first_true(tag, result));
                        break 'outer;
                    }
                    self.m().cursor = self.cursor.add(stride);
                }
            }
            // Scalar fallback for remaining tail characters after the last full SIMD
            // block. When the SIMD loop found a match, *cursor is already a special
            // character and this immediately breaks.
            'outer: while self.cursor < self.end {
                'next: {
                    let c = *self.cursor;
                    if c > Latin1::MAX_CHAR {
                        bits |= c as u32;
                        break 'next;
                    }
                    if may_terminate_json_string(*CHARACTER_JSON_SCAN_FLAGS.p().cast::<u8>().offset(c as isize)) {
                        break 'outer;
                    }
                }
                self.m().cursor = self.cursor.add(1);
            }
            if self.is_at_end() {
                self.report_unexpected_token(
                    JsonToken::ILLEGAL,
                    optional_2::from_value(MessageTemplate::JsonParseUnterminatedString),
                );
                break;
            }
            if *self.cursor == b'"' as u16 {
                let end = self.position();
                self.advance();
                let length = end.wrapping_sub(offset);
                let convert: bool = if size_of::<u16>() == 1 {
                    bits > Latin1::MAX_CHAR as u32
                } else {
                    bits <= Latin1::MAX_CHAR as u32
                };
                return JsonString::with_start(start, length, convert, needs_internalization, has_escape);
            }
            if *self.cursor == 92 {
                has_escape = true;
                let c = self.next_character();
                if !is_in_range_u32_i32(c, 0, Latin1::MAX_CHAR as i32) {
                    self.report_unexpected_character(c);
                    break;
                }
                match get_escape_kind(*CHARACTER_JSON_SCAN_FLAGS.p().cast::<u8>().offset(c as isize)) {
                    EscapeKind::Self_
                    | EscapeKind::Backspace
                    | EscapeKind::Tab
                    | EscapeKind::NewLine
                    | EscapeKind::FormFeed
                    | EscapeKind::CarriageReturn => {
                        offset = offset.wrapping_add(1);
                    }
                    EscapeKind::Unicode => {
                        let value = self.scan_unicode_character();
                        if value == INVALID_UNICODE_CHARACTER {
                            self.report_unexpected_token(
                                JsonToken::ILLEGAL,
                                optional_2::from_value(MessageTemplate::JsonParseBadUnicodeEscape),
                            );
                            return JsonString::new();
                        }
                        bits |= value;
                        // \uXXXX results in either 1 or 2 Utf16 characters, depending on
                        // whether the decoded value requires a surrogate pair.
                        offset = offset.wrapping_add((5 - (value > Utf16::MAX_NON_SURROGATE_CHAR_CODE) as i32) as u32);
                    }
                    EscapeKind::Illegal => {
                        self.report_unexpected_token(
                            JsonToken::ILLEGAL,
                            optional_2::from_value(MessageTemplate::JsonParseBadEscapedCharacter),
                        );
                        return JsonString::new();
                    }
                }
                self.advance();
                continue;
            }
            // DCHECK_LT(*cursor, 0x20);
            self.report_unexpected_token(
                JsonToken::ILLEGAL,
                optional_2::from_value(MessageTemplate::JsonParseBadControlCharacter),
            );
            break;
        }
        JsonString::new()
    }
}

impl JsonParser<u8> {
    #[inline(always)]
    pub unsafe fn is_next_token<const N: u8>(&self, cursor: Ptr<u8>) -> bool {
        let expected_char: u8 = N;
        cursor < self.end && *cursor == expected_char
    }

    #[inline(always)]
    pub unsafe fn scan_literal_local_cursor<const N: usize>(
        &self,
        cursor: Ptr<LocalCursor<u8>>,
        s: Ptr<[i8; N]>,
    ) -> bool {
        // DCHECK_LT(cursor, end);
        // There's at least 1 character, we always consume a character and compare
        // the next character. The first character was compared before we jumped
        // to ScanLiteral.
        let remaining = rt::ptr_diff(self.end, *cursor.to_ptr_ref()) as usize;
        if remaining >= N - 1 && compare_chars_equal_i8_2(s.cast::<i8>().add(1), (*cursor.to_ptr_ref()).add(1), N - 2) {
            cursor.add_assign((N - 1) as isize);
            return true;
        }
        cursor.post_inc(0);
        let mut i: usize = 0;
        while i < (N - 2).min(remaining.wrapping_sub(1)) {
            if *s.cast::<i8>().add(1).add(i) as i32 != (*cursor).deref() as i32 {
                cursor.release();
                self.report_unexpected_character(*self.cursor as u32);
                return false;
            }
            cursor.post_inc(0);
            i += 1;
        }
        // DCHECK_EQ(cursor, end);
        cursor.release();
        self.report_unexpected_token(JsonToken::EOS, optional_2::from_nullopt_t(NULLOPT));
        false
    }
}

impl JsonParser<u16> {
    #[inline(always)]
    pub unsafe fn is_next_token<const N: u16>(&self, cursor: Ptr<u16>) -> bool {
        let expected_char: u16 = N;
        cursor < self.end && *cursor == expected_char
    }

    #[inline(always)]
    pub unsafe fn scan_literal_local_cursor<const N: usize>(
        &self,
        cursor: Ptr<LocalCursor<u16>>,
        s: Ptr<[i8; N]>,
    ) -> bool {
        // DCHECK_LT(cursor, end);
        // There's at least 1 character, we always consume a character and compare
        // the next character. The first character was compared before we jumped
        // to ScanLiteral.
        let remaining = rt::ptr_diff(self.end, *cursor.to_ptr_ref()) as usize;
        if remaining >= N - 1 && compare_chars_equal_i8_2(s.cast::<i8>().add(1), (*cursor.to_ptr_ref()).add(1), N - 2) {
            cursor.add_assign((N - 1) as isize);
            return true;
        }
        cursor.post_inc(0);
        let mut i: usize = 0;
        while i < (N - 2).min(remaining.wrapping_sub(1)) {
            if *s.cast::<i8>().add(1).add(i) as i32 != (*cursor).deref() as i32 {
                cursor.release();
                self.report_unexpected_character(*self.cursor as u32);
                return false;
            }
            cursor.post_inc(0);
            i += 1;
        }
        // DCHECK_EQ(cursor, end);
        cursor.release();
        self.report_unexpected_token(JsonToken::EOS, optional_2::from_nullopt_t(NULLOPT));
        false
    }
}

/// Shorter string values are internalized if there is a chance that they
/// repeat.
pub const MAX_INTERNALIZED_STRING_VALUE_LENGTH: u32 = 10;

pub const MAX_INLINE_ARRAY_LENGTH: u32 = 1024;

pub const MAX_CONTEXT_CHARACTERS: i32 = 10;

impl rt::Destroy for JsonParser<u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParser<u8>) { JsonParser::<u8>::destroy(&*this) }
}

impl rt::Destroy for JsonParser<u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParser<u16>) { JsonParser::<u16>::destroy(&*this) }
}

impl<Char: Copy> NewWithZone<Ptr<JsonContinuation<Char>>, false, (), (), (), false> for JsonContinuation<Char> {
    #[inline(always)]
    unsafe fn new(other: Ptr<JsonContinuation<Char>>) -> Self { JsonContinuation::<Char>::new_move(other) }
}

rt::forward!(JsonContinuation<u8> as Type: type_(&self) -> JsonContinuationType = Self::type_);
rt::forward!(JsonContinuation<u16> as Type: type_(&self) -> JsonContinuationType = Self::type_);
rt::forward!(JsonParser<u8> as CurrentCharacter: current_character(&self) -> u32 = Self::current_character);
rt::forward!(JsonParser<u16> as CurrentCharacter: current_character(&self) -> u32 = Self::current_character);

impl<const N: u8, const N_2: u8> IsNextToken<u8, N, N_2, 0> for JsonParser<u8> {
    #[inline(always)]
    unsafe fn is_next_token(&self, cursor: Ptr<u8>) -> bool { JsonParser::<u8>::is_next_token::<N_2>(self, cursor) }
}

impl<const N: u8, const N_2: u16> IsNextToken<u16, N, 0, N_2> for JsonParser<u16> {
    #[inline(always)]
    unsafe fn is_next_token(&self, cursor: Ptr<u16>) -> bool { JsonParser::<u16>::is_next_token::<N_2>(self, cursor) }
}

impl<const N: usize> ScanLiteral<u8, N> for JsonParser<u8> {
    #[inline(always)]
    unsafe fn scan_literal(&self, cursor: Ptr<LocalCursor<u8>>, s: Ptr<[i8; N]>) -> bool {
        JsonParser::<u8>::scan_literal_local_cursor::<N>(self, cursor, s)
    }
}

impl<const N: usize> ScanLiteral<u16, N> for JsonParser<u16> {
    #[inline(always)]
    unsafe fn scan_literal(&self, cursor: Ptr<LocalCursor<u16>>, s: Ptr<[i8; N]>) -> bool {
        JsonParser::<u16>::scan_literal_local_cursor::<N>(self, cursor, s)
    }
}

pub trait ScanLiteral<Char, const N: usize>: Sized {
    unsafe fn scan_literal(&self, cursor: Ptr<LocalCursor<Char>>, s: Ptr<[i8; N]>) -> bool;
}

pub trait UpdatePointers: Sized {
    unsafe fn update_pointers(&self);
}

rt::forward!(JsonParser<u8> as UpdatePointers: update_pointers(&self) = Self::update_pointers);
rt::forward!(JsonParser<u16> as UpdatePointers: update_pointers(&self) = Self::update_pointers);

/// Table of one-character tokens, by character (0x00..0xFF only).
pub static ONE_CHAR_JSON_TOKENS: rt::Const<[JsonToken; 256]> = rt::Const::new([
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::WHITESPACE,
    JsonToken::WHITESPACE,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::WHITESPACE,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::WHITESPACE,
    JsonToken::ILLEGAL,
    JsonToken::STRING,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::COMMA,
    JsonToken::NUMBER,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::NUMBER,
    JsonToken::NUMBER,
    JsonToken::NUMBER,
    JsonToken::NUMBER,
    JsonToken::NUMBER,
    JsonToken::NUMBER,
    JsonToken::NUMBER,
    JsonToken::NUMBER,
    JsonToken::NUMBER,
    JsonToken::NUMBER,
    JsonToken::COLON,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::LBRACK,
    JsonToken::ILLEGAL,
    JsonToken::RBRACK,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::FALSE_LITERAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::NULL_LITERAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::TRUE_LITERAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::LBRACE,
    JsonToken::ILLEGAL,
    JsonToken::RBRACE,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
    JsonToken::ILLEGAL,
]);

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EscapeKind {
    Illegal,
    Self_,
    Backspace,
    Tab,
    NewLine,
    FormFeed,
    CarriageReturn,
    Unicode,
}

impl EscapeKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Unicode as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn may_terminate_json_string(flags: u8) -> bool {
    BitField::<bool, 3, 1, u8>::decode::<{ BitField::<bool, 3, 1, u8>::MASK_BOOL }>(flags)
}

#[inline]
pub unsafe fn get_escape_kind(flags: u8) -> EscapeKind { EscapeKindField::decode(flags) }

#[inline]
pub unsafe fn is_number_continuation(flags: u8) -> bool {
    BitField::<bool, 4, 1, u8>::decode::<{ BitField::<bool, 4, 1, u8>::MASK_BOOL }>(flags)
}

/// Table of one-character scan flags, by character (0x00..0xFF only).
pub static CHARACTER_JSON_SCAN_FLAGS: rt::Const<[u8; 256]> = rt::Const::new([
    8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 0, 0, 9, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 16, 1, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 2, 0, 0, 16, 5, 0, 0, 0, 0, 0, 0, 0,
    4, 0, 0, 0, 6, 0, 3, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
]);

#[inline]
pub unsafe fn is_json_number_continuation_u8(c: u8) -> bool {
    is_number_continuation(*CHARACTER_JSON_SCAN_FLAGS.p().cast::<u8>().offset(c as isize))
}

#[inline]
pub unsafe fn is_json_number_continuation_u16(c: u16) -> bool {
    if c > Latin1::MAX_CHAR {
        return false;
    }
    is_number_continuation(*CHARACTER_JSON_SCAN_FLAGS.p().cast::<u8>().offset(c as isize))
}

#[inline(always)]
pub unsafe fn scan_up_to8_more_decimal_digits_u8(cursor: Ptr<Ptr<u8>>, end: Ptr<u8>, smi_value: Ptr<i32>) {
    if rt::ptr_diff(end, *cursor) >= 8 {
        let mut digits = read4_to_u32((*cursor).cast());
        if is_made_of_four_digits_fast(digits) {
            *smi_value.m() = (*smi_value).wrapping_mul(10000).wrapping_add(parse_four_digits_unrolled(digits) as i32);
            *cursor.m() = (*cursor).add(4);
            digits = read4_to_u32((*cursor).cast());
            if is_made_of_four_digits_fast(digits) {
                *smi_value.m() =
                    (*smi_value).wrapping_mul(10000).wrapping_add(parse_four_digits_unrolled(digits) as i32);
                *cursor.m() = (*cursor).add(4);
                return;
            }
        }
        for _ in 0..3i32 {
            if !is_decimal_digit(**cursor as u32) {
                break;
            }
            *smi_value.m() = (*smi_value).wrapping_mul(10).wrapping_add(**cursor as i32 - b'0' as i32);
            *cursor.m() = (*cursor).add(1);
        }
    } else {
        while *cursor < end && is_decimal_digit(**cursor as u32) {
            *smi_value.m() = (*smi_value).wrapping_mul(10).wrapping_add(**cursor as i32 - b'0' as i32);
            *cursor.m() = (*cursor).add(1);
        }
    }
}

#[inline(always)]
pub unsafe fn scan_up_to8_more_decimal_digits_u16(cursor: Ptr<Ptr<u16>>, end: Ptr<u16>, smi_value: Ptr<i32>) {
    if rt::ptr_diff(end, *cursor) >= 8 {
        for _ in 0..8i32 {
            if !is_decimal_digit(**cursor as u32) {
                break;
            }
            *smi_value.m() = (*smi_value).wrapping_mul(10).wrapping_add(**cursor as i32 - b'0' as i32);
            *cursor.m() = (*cursor).add(1);
        }
    } else {
        while *cursor < end && is_decimal_digit(**cursor as u32) {
            *smi_value.m() = (*smi_value).wrapping_mul(10).wrapping_add(**cursor as i32 - b'0' as i32);
            *cursor.m() = (*cursor).add(1);
        }
    }
}

impl JsonParseInternalizer {
    pub unsafe fn internalize(
        isolate: Ptr<Isolate>,
        result: DirectHandle<Object, Handle<Object>>,
        reviver: Handle<Object>,
        source: Handle_2<String>,
        val_node: MaybeHandle<Object>,
        pass_context_argument: bool,
    ) -> MaybeHandle<Object> {
        rt::dcheck!(is_callable(reviver.deref_object()));
        let internalizer = Self::new(isolate, cast::<JSReceiver, Object, _, _>(reviver), source);
        let holder = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let name = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().empty_string());
        JSObject::add_property(isolate, holder, DirectHandle::from_direct_handle(name), result, NONE);
        if pass_context_argument {
            // Three-argument reviver, so we add a context argument to each
            // callback to the reviver, and that context object will normally
            // have a source property.
            internalizer
                .internalize_json_property::<{ ReviverMode::WithSource as u32 }, { ReviverMode::WithoutSource as u32 }>(
                    DirectHandle::from_direct_handle_js_object(holder),
                    name,
                    val_node,
                    result,
                )
        } else {
            // Faster two-argument reviver.
            internalizer.internalize_json_property::<{ ReviverMode::WithoutContext as u32 }, { ReviverMode::WithoutContext as u32 }>(DirectHandle::from_direct_handle_js_object(holder), name, val_node, DirectHandle::new())
        }
    }

    pub unsafe fn internalize_json_property<const REVIVER_MODE: u32, const N: u32>(
        &self,
        holder: DirectHandle<JSReceiver>,
        name: DirectHandle<String>,
        val_node: MaybeHandle<Object>,
        snapshot: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeHandle<Object> {
        // DCHECK_EQ(val_node.is_null(), snapshot.is_null());
        // DCHECK_NE(initial_reviver_mode == WithSource, val_node.is_null());
        // DCHECK(is_callable(*reviver));
        rt::scoped!(HandleScope, outer_scope = HandleScope::new(self.isolate));
        let mut value = Handle::<Object>::new();
        if !Object::get_property_or_element(
            self.isolate,
            DirectHandle::from_direct_handle_js_receiver(holder),
            DirectHandle::from_direct_handle(name),
        )
        .to_2(value.p())
        {
            // DCHECK((isolate)->has_exception());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // When reviver_mode == WithSource, the source text is passed
        // to the reviver if the reviver has not mucked with the originally parsed
        // value.
        let mut reviver_mode = ReviverMode::WithoutContext;
        if REVIVER_MODE == ReviverMode::WithSource as u32
            && !Object::same_value(value.deref_object(), snapshot.deref_object())
        {
            reviver_mode = Self::no_source(ReviverMode::from_raw(REVIVER_MODE));
        } else {
            reviver_mode = ReviverMode::from_raw(REVIVER_MODE);
        }
        if is_js_receiver(value.deref_object()) {
            // Value is non-primitive, so we may have to recurse deeper.
            let object = cast::<JSReceiver, Object, _, Handle_2<JSReceiver>>(value);
            let is_array = Object::is_array(DirectHandle::from_handle_js_receiver(object));
            if is_array.is_nothing() {
                return MaybeHandle::new();
            }
            if is_array.from_just() {
                let mut length_object = DirectHandle::<Object, Handle<Object>>::new();
                if !Object::get_length_from_array_like(self.isolate, DirectHandle::from_handle(object))
                    .to_direct_handle_ptr(length_object.p())
                {
                    // DCHECK((isolate)->has_exception());
                    return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                }
                let length = Object::number_value_object(length_object.deref_object());
                if matches!(reviver_mode, ReviverMode::WithSource) {
                    let val_nodes_and_snapshots =
                        cast::<FixedArray, Object, _, Handle_2<FixedArray>>(val_node.to_handle_checked_2());
                    let snapshot_length = *Ptr::to(&mut val_nodes_and_snapshots.ulength()).value_move() / 2;
                    let mut i: u32 = 0;
                    while (i as f64) < length {
                        {
                            let _inner_scope = rt::scoped(HandleScope::new(self.isolate));
                            let index = DirectHandle::<Object, Handle<Object>>::from_handle_number(
                                self.isolate.factory().new_number_young(i as f64),
                            );
                            let index_name =
                                self.isolate.factory().number_to_string_with_number(index, NumberCacheMode::Both);
                            // Even if the array pointer snapshot matched, it's possible the
                            // array had new elements added that are not in the snapshotted
                            // elements.
                            let rv: bool = if i < snapshot_length {
                                self.recurse_and_apply::<{ ReviverMode::WithSource as u32 }, { ReviverMode::WithoutSource as u32 }>(object, index_name, handle(val_nodes_and_snapshots.get(i * 2), self.isolate), handle(val_nodes_and_snapshots.get(i * 2 + 1), self.isolate))
                            } else {
                                self.recurse_and_apply::<{ ReviverMode::WithoutSource as u32 }, { ReviverMode::WithoutSource as u32 }>(object, index_name, Handle::new(), Handle::new())
                            };
                            if !rv {
                                return MaybeHandle::new();
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                } else {
                    // DCHECK(reviver_mode == WithoutSource || reviver_mode == WithoutContext);
                    let mut i: i32 = 0;
                    while (i as f64) < length {
                        {
                            let _inner_scope = rt::scoped(HandleScope::new(self.isolate));
                            let index = DirectHandle::<Object, Handle<Object>>::from_handle_number(
                                self.isolate.factory().new_number_young(i as f64),
                            );
                            let index_name =
                                self.isolate.factory().number_to_string_with_number(index, NumberCacheMode::Both);
                            if !self.recurse_and_apply::<N, N>(object, index_name, Handle::new(), Handle::new()) {
                                return MaybeHandle::new();
                            }
                        }
                        i = i.wrapping_add(1);
                    }
                }
            } else {
                // DCHECK(!is_array.from_just());  // It's a non-primitive, non-array.
                let mut contents = <DirectHandle<FixedArray>>::new();
                if !KeyAccumulator::get_keys_isolate(
                    self.isolate,
                    DirectHandle::from_handle(object),
                    KeyCollectionMode::OwnOnly,
                    ENUMERABLE_STRINGS,
                    GetKeysConversion::ConvertToString,
                    false,
                    false,
                )
                .to_direct_handle_direct_handle_ptr(contents.p())
                {
                    // DCHECK((isolate)->has_exception());
                    return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
                }
                if matches!(reviver_mode, ReviverMode::WithSource) {
                    let val_nodes_and_snapshots = cast::<ObjectTwoHashTable, Object, _, Handle_2<ObjectTwoHashTable>>(
                        val_node.to_handle_checked_2(),
                    );
                    let contents_len = *Ptr::to(&mut contents.ulength()).value_move();
                    for i in 0..contents_len {
                        let _inner_scope = rt::scoped(HandleScope::new(self.isolate));
                        let key_name = Handle_2::with_object(
                            cast::<String, Object, _, Tagged<String>>(contents.get(i)),
                            self.isolate,
                        );
                        let property_val_node_and_snapshot =
                            val_nodes_and_snapshots.lookup(DirectHandle::from_handle_string(key_name));
                        let property_val_node = Handle::<Object>::with_object_object(
                            *property_val_node_and_snapshot.index_mut(0),
                            self.isolate,
                        );
                        let property_snapshot = Handle::<Object>::with_object_object(
                            *property_val_node_and_snapshot.index_mut(1),
                            self.isolate,
                        );
                        // Even if the object pointer snapshot matched, it's possible the
                        // object had new properties added that are not in the snapshotted
                        // contents.
                        let rv: bool = if !is_the_hole_object(property_snapshot.deref_object()) {
                            self.recurse_and_apply::<{ ReviverMode::WithSource as u32 }, { ReviverMode::WithoutSource as u32 }>(object, key_name, property_val_node, property_snapshot)
                        } else {
                            self.recurse_and_apply::<{ ReviverMode::WithoutSource as u32 }, { ReviverMode::WithoutSource as u32 }>(object, key_name, Handle::new(), Handle::new())
                        };
                        if !rv {
                            return MaybeHandle::new();
                        }
                    }
                } else {
                    // DCHECK(reviver_mode == WithoutSource || reviver_mode == WithoutContext);
                    let contents_len = *Ptr::to(&mut contents.ulength()).value_move();
                    for i in 0..contents_len {
                        let _inner_scope = rt::scoped(HandleScope::new(self.isolate));
                        let key_name = Handle_2::with_object(
                            cast::<String, Object, _, Tagged<String>>(contents.get(i)),
                            self.isolate,
                        );
                        if !self.recurse_and_apply::<N, N>(object, key_name, Handle::new(), Handle::new()) {
                            return MaybeHandle::new();
                        }
                    }
                }
            }
        }
        // Done recursing.

        if matches!(reviver_mode, ReviverMode::WithoutContext) {
            let mut args: [DirectHandle<Object, Handle<Object>>; 2] = [
                DirectHandle::<Object, Handle<Object>>::from_direct_handle(name),
                DirectHandle::<Object, Handle<Object>>::from_handle(value),
            ];
            let mut result = Handle::<Object>::new();
            if !Execution::call(
                self.isolate,
                DirectHandle::from_handle_js_receiver(self.reviver),
                DirectHandle::from_direct_handle_js_receiver(holder),
                vector_of_2(args.p()).to_vector(),
            )
            .to_2(result.p())
            {
                // DCHECK((isolate)->has_exception());
                return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return MaybeHandle::from_handle_2(outer_scope.close_and_escape_handle::<_, TaggedObject>(result));
        }
        let context = <DirectHandle<JSObject>>::from_handle(self.isolate.factory().new_js_object(
            DirectHandle::from_handle(self.isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        if matches!(reviver_mode, ReviverMode::WithSource) {
            let val = val_node.to_handle_checked_2();
            if is_string(val.deref_object()) {
                JSReceiver::create_data_property(
                    self.isolate,
                    DirectHandle::from_direct_handle_js_object(context),
                    DirectHandle::from_handle_internalized_string(self.isolate.factory().source_string()),
                    DirectHandle::from_handle(val),
                    just(ShouldThrow::ThrowOnError),
                )
                .check();
            }
        }
        let mut args: [DirectHandle<Object, Handle<Object>>; 3] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle(name),
            DirectHandle::<Object, Handle<Object>>::from_handle(value),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_object(context),
        ];
        let mut result = Handle::<Object>::new();
        if !Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_receiver(self.reviver),
            DirectHandle::from_direct_handle_js_receiver(holder),
            vector_of_2(args.p()).to_vector(),
        )
        .to_2(result.p())
        {
            // DCHECK((isolate)->has_exception());
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeHandle::from_handle_2(outer_scope.close_and_escape_handle::<_, TaggedObject>(result))
    }

    pub unsafe fn recurse_and_apply<const REVIVER_MODE: u32, const N: u32>(
        &self,
        holder: Handle_2<JSReceiver>,
        name: Handle_2<String>,
        val_node: Handle<Object>,
        snapshot: Handle<Object>,
    ) -> bool {
        stack_check!(self.isolate, false);
        // DCHECK(is_callable(*reviver));
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        if !self
            .internalize_json_property::<REVIVER_MODE, N>(
                DirectHandle::from_handle(holder),
                DirectHandle::from_handle(name),
                MaybeHandle::from_handle_2(val_node),
                DirectHandle::from_handle(snapshot),
            )
            .to_direct_handle(result.p())
        {
            // DCHECK((isolate)->has_exception());
            return false;
        }
        let change_result: Maybe<bool> = if is_undefined_object(result.deref_object()) {
            JSReceiver::delete_property_or_element(
                self.isolate,
                DirectHandle::from_handle(holder),
                DirectHandle::from_handle_string(name),
                LanguageMode::Sloppy,
            )
        } else {
            let mut desc = PropertyDescriptor::new();
            desc.set_value(cast::<JSAny, Object, _, _>(result));
            desc.set_configurable(true);
            desc.set_enumerable(true);
            desc.set_writable(true);
            JSReceiver::define_own_property(
                self.isolate,
                DirectHandle::from_handle(holder),
                DirectHandle::from_handle_string(name),
                desc.p(),
                just(ShouldThrow::DontThrow),
            )
        };
        maybe_return!(change_result, false);
        true
    }
}

rt::forward!(JsonParser<u8> as Construct: construct(&self, isolate: Ptr<Isolate>, source: Handle_2<String>, script_details: OptionalScriptDetails) = Self::construct);
rt::forward!(JsonParser<u16> as Construct: construct(&self, isolate: Ptr<Isolate>, source: Handle_2<String>, script_details: OptionalScriptDetails) = Self::construct);
rt::forward!(JsonParser<u8> as GetErrorMessageWithEllipses: get_error_message_with_ellipses(&self, arg: Ptr<DirectHandle<Object, Handle<Object>>>, arg2: Ptr<DirectHandle<Object, Handle<Object>>>, pos: i32) -> MessageTemplate = Self::get_error_message_with_ellipses);
rt::forward!(JsonParser<u16> as GetErrorMessageWithEllipses: get_error_message_with_ellipses(&self, arg: Ptr<DirectHandle<Object, Handle<Object>>>, arg2: Ptr<DirectHandle<Object, Handle<Object>>>, pos: i32) -> MessageTemplate = Self::get_error_message_with_ellipses);

pub trait GetErrorMessageWithEllipses: Sized {
    unsafe fn get_error_message_with_ellipses(
        &self,
        arg: Ptr<DirectHandle<Object, Handle<Object>>>,
        arg2: Ptr<DirectHandle<Object, Handle<Object>>>,
        pos: i32,
    ) -> MessageTemplate;
}

rt::forward!(JsonParser<u8> as CalculateFileLocation: calculate_file_location(&self, line: Ptr<DirectHandle<Object, Handle<Object>>>, column: Ptr<DirectHandle<Object, Handle<Object>>>) = Self::calculate_file_location);
rt::forward!(JsonParser<u16> as CalculateFileLocation: calculate_file_location(&self, line: Ptr<DirectHandle<Object, Handle<Object>>>, column: Ptr<DirectHandle<Object, Handle<Object>>>) = Self::calculate_file_location);

pub trait CalculateFileLocation: Sized {
    unsafe fn calculate_file_location(
        &self,
        line: Ptr<DirectHandle<Object, Handle<Object>>>,
        column: Ptr<DirectHandle<Object, Handle<Object>>>,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseJsonClosure<Char> {
    pub _empty: u8,
    pub _of: PhantomData<Char>,
}

impl<Char: Copy> ParseJsonClosure<Char> {
    #[inline]
    pub unsafe fn call(&self) -> i32 { 0 }
}

pub unsafe fn get_token_for_character_u8(c: u8) -> JsonToken {
    if c as i32 <= Latin1::MAX_CHAR as i32 {
        *ONE_CHAR_JSON_TOKENS.p().cast::<JsonToken>().offset(c as isize)
    } else {
        JsonToken::ILLEGAL
    }
}

pub unsafe fn get_token_for_character_u16(c: u16) -> JsonToken {
    if c <= Latin1::MAX_CHAR {
        *ONE_CHAR_JSON_TOKENS.p().cast::<JsonToken>().offset(c as isize)
    } else {
        JsonToken::ILLEGAL
    }
}

rt::forward!(u8 as GetTokenForCharacter: get_token_for_character(c: Self) -> JsonToken = get_token_for_character_u8);
rt::forward!(u16 as GetTokenForCharacter: get_token_for_character(c: Self) -> JsonToken = get_token_for_character_u16);

pub trait GetTokenForCharacter: Sized {
    unsafe fn get_token_for_character(c: Self) -> JsonToken;
}

rt::forward!(JsonParser<u8> as ScanJsonPropertyKey<u8>: scan_json_property_key(&self, cont: Ptr<JsonContinuation<u8>>) -> JsonString = Self::scan_json_property_key);
rt::forward!(JsonParser<u16> as ScanJsonPropertyKey<u16>: scan_json_property_key(&self, cont: Ptr<JsonContinuation<u16>>) -> JsonString = Self::scan_json_property_key);

impl JsonMapCache {
    #[inline]
    pub unsafe fn lookup(isolate: Ptr<Isolate>, hash: u32) -> Handle_2<Map> {
        let cache = isolate.raw_native_context().json_map_cache();
        let entry = Self::entry_for(hash);
        let mut map = TaggedHeapObject::new();
        if cache.get(entry as u32).ne_strong(Smi::from_int((hash >> 2) as i32).base)
            || !cache.get(entry.wrapping_add(1) as u32).get_heap_object_if_weak_weak(map.p())
        {
            return Handle_2::new();
        }
        handle(cast::<Map, HeapObject, _, Tagged<Map>>(map), isolate)
    }

    #[inline]
    pub unsafe fn add(isolate: Ptr<Isolate>, hash: u32, map: Tagged<Map>) {
        let properties = map.number_of_own_descriptors();
        if properties == 0 || map.is_detached(isolate) {
            return;
        }
        // A key that came twice leaves a field unused. Objects without it shouldn't
        // get that field.
        if properties != map.get_in_object_properties() {
            return;
        }
        let cache = isolate.raw_native_context().json_map_cache();
        let entry = Self::entry_for(hash);
        cache.set(entry as u32, Smi::from_int((hash >> 2) as i32));
        cache.set_value(entry.wrapping_add(1) as u32, TaggedUnion::from_tagged_weak(make_weak(map)), DEFAULT_MODE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedPropertyValueIterator {
    /// We need to store both the current iterator and the iterator end, since we
    /// don't want to iterate past the end on operator++ if the last property is an
    /// index property.
    pub it: Ptr<JsonProperty>,
    pub end: Ptr<JsonProperty>,
}

impl NamedPropertyValueIterator {
    #[inline]
    // DCHECK_LE(it, end);
    // DCHECK_IMPLIES(it != end, !it->string.is_index());
    pub unsafe fn new(it: Ptr<JsonProperty>, end: Ptr<JsonProperty>) -> Self { Self { it, end } }

    #[inline]
    pub unsafe fn get_next(&self) -> TaggedObject {
        rt::dcheck!(self.it < self.end);
        let value = self.it.value.deref_object();
        loop {
            self.m().it = self.it.add(1);
            if !(self.it != self.end && self.it.string.is_index()) {
                break;
            }
        }
        value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedPropertyIterator<Char> {
    pub parser: Ptr<JsonParser<Char>>,
    pub start: Ptr<JsonProperty>,
    pub it: Ptr<JsonProperty>,
    pub end: Ptr<JsonProperty>,
}

pub const SUPPORTS_RAW_KEYS: bool = true;

pub const MAY_HAVE_DUPLICATE_KEYS: bool = true;

impl<Char: Copy> NamedPropertyIterator<Char> {
    #[inline]
    pub unsafe fn new(parser: Ptr<JsonParser<Char>>, it: Ptr<JsonProperty>, end: Ptr<JsonProperty>) -> Self {
        let mut this = Self { parser, start: Ptr::null(), it, end };
        // DCHECK_LE(it, end);
        while this.it != this.end && this.it.string.is_index() {
            this.it = this.it.add(1);
        }
        this.start = this.it;
        this
    }

    #[inline]
    pub unsafe fn advance(&self) {
        // DCHECK_LT(it, end);
        loop {
            self.m().it = self.it.add(1);
            if !(self.it != self.end && self.it.string.is_index()) {
                break;
            }
        }
    }

    #[inline]
    // DCHECK_LE(it, end);
    pub unsafe fn done(&self) -> bool { self.it == self.end }

    #[inline]
    pub unsafe fn get_key_chars(&self) -> Vector<Char> { self.parser.get_key_chars(self.it.string) }

    #[inline]
    pub unsafe fn get_key(&self, expected_key_hint: Handle_2<String>) -> Handle_2<InternalizedString>
    where
        JsonParser<Char>: MakeString,
    {
        cast::<InternalizedString, String, _, _>(<JsonParser<Char> as MakeString>::make_string(
            &self.parser,
            self.it.string.p(),
            expected_key_hint,
        ))
    }

    #[inline]
    pub unsafe fn get_value(&self, will_revisit_value: bool) -> Handle<Object> {
        // Revisiting values is free, so we don't need to cache the value anywhere.
        self.it.value
    }

    #[inline]
    pub unsafe fn revisit_values(&self) -> NamedPropertyValueIterator {
        NamedPropertyValueIterator::new(self.start, self.end)
    }
}

pub trait MakeString: Sized {
    unsafe fn make_string(&self, string: Ptr<JsonString>, hint: Handle_2<String>) -> Handle_2<String>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildJsonArrayClosure<Char> {
    pub this_: Ptr<JsonParser<Char>>,
    pub start: usize,
}

impl<Char: Copy> BuildJsonArrayClosure<Char> {
    #[inline]
    pub unsafe fn call(&self, i: u32) -> TaggedObject {
        (*self.this_.element_stack.index_mut(self.start.wrapping_add(i as usize))).deref_object()
    }
}

pub trait ScanJsonString: Sized {
    unsafe fn scan_json_string(&self, needs_internalization: bool, scanned: u32) -> JsonString;
}

pub trait CurrentCharacter: Sized {
    unsafe fn current_character(&self) -> u32;
}

pub trait ParseFastJsonString<Char>: Sized {
    unsafe fn parse_fast_json_string(&self, cursor: Ptr<LocalCursor<Char>>) -> MaybeHandle<Object>;
}

rt::forward!(JsonParser<u8> as SkipWhitespace<u8>: skip_whitespace(&self, cursor: Ptr<LocalCursor<u8>>) = Self::skip_whitespace);
rt::forward!(JsonParser<u16> as SkipWhitespace<u16>: skip_whitespace(&self, cursor: Ptr<LocalCursor<u16>>) = Self::skip_whitespace);

pub trait SkipWhitespace<Char>: Sized {
    unsafe fn skip_whitespace(&self, cursor: Ptr<LocalCursor<Char>>);
}

pub trait IsNextToken<Char, const TOKEN: u8, const N: u8, const M: u16>: Sized {
    unsafe fn is_next_token(&self, cursor: Ptr<Char>) -> bool;
}

impl<T: Copy, const N: u8, const M: u16> Check<T, { JsonToken::COLON as u8 }, N, M> for JsonParser<T>
where
    Self: IsNextToken<T, { JsonToken::COLON as u8 }, N, M> + SkipWhitespace<T>,
    T: GetTokenForCharacter,
{
    #[inline(always)]
    unsafe fn check(&self, cursor: Ptr<LocalCursor<T>>) -> bool {
        JsonParser::<T>::check_with_cursor::<{ JsonToken::COLON as u8 }, N, M>(self, cursor)
    }
}

impl<T: Copy, const N: u8, const M: u16> Check<T, { JsonToken::COMMA as u8 }, N, M> for JsonParser<T>
where
    Self: IsNextToken<T, { JsonToken::COMMA as u8 }, N, M> + SkipWhitespace<T>,
    T: GetTokenForCharacter,
{
    #[inline(always)]
    unsafe fn check(&self, cursor: Ptr<LocalCursor<T>>) -> bool {
        JsonParser::<T>::check_with_cursor::<{ JsonToken::COMMA as u8 }, N, M>(self, cursor)
    }
}

impl<T: Copy, const N: u8, const M: u16> Check<T, { JsonToken::RBRACE as u8 }, N, M> for JsonParser<T>
where
    Self: IsNextToken<T, { JsonToken::RBRACE as u8 }, N, M> + SkipWhitespace<T>,
    T: GetTokenForCharacter,
{
    #[inline(always)]
    unsafe fn check(&self, cursor: Ptr<LocalCursor<T>>) -> bool {
        JsonParser::<T>::check_with_cursor::<{ JsonToken::RBRACE as u8 }, N, M>(self, cursor)
    }
}

impl<T: Copy, const N: u8, const M: u16> Check<T, { JsonToken::RBRACK as u8 }, N, M> for JsonParser<T>
where
    Self: IsNextToken<T, { JsonToken::RBRACK as u8 }, N, M> + SkipWhitespace<T>,
    T: GetTokenForCharacter,
{
    #[inline(always)]
    unsafe fn check(&self, cursor: Ptr<LocalCursor<T>>) -> bool {
        JsonParser::<T>::check_with_cursor::<{ JsonToken::RBRACK as u8 }, N, M>(self, cursor)
    }
}

impl<T: Copy, const N: u8, const M: u16> Check<T, { JsonToken::STRING as u8 }, N, M> for JsonParser<T>
where
    Self: IsNextToken<T, { JsonToken::STRING as u8 }, N, M> + SkipWhitespace<T>,
    T: GetTokenForCharacter,
{
    #[inline(always)]
    unsafe fn check(&self, cursor: Ptr<LocalCursor<T>>) -> bool {
        JsonParser::<T>::check_with_cursor::<{ JsonToken::STRING as u8 }, N, M>(self, cursor)
    }
}

impl<Char: Copy> Check<Char, { JsonToken::EOS as u8 }, 0, 0> for JsonParser<Char>
where
    Self: SkipWhitespace<Char>,
    Char: GetTokenForCharacter,
{
    #[inline(always)]
    unsafe fn check(&self, cursor: Ptr<LocalCursor<Char>>) -> bool {
        JsonParser::<Char>::check_with_cursor_eos(self, cursor)
    }
}

pub trait Check<Char, const TOKEN: u8, const N: u8, const M: u16>: Sized {
    unsafe fn check(&self, cursor: Ptr<LocalCursor<Char>>) -> bool;
}

rt::forward!(JsonParser<u8> as FastKeyMatch<u8>: fast_key_match(&self, key_chars: Ptr<u8>, key_length: u32, cursor: Ptr<u8>) -> bool = Self::fast_key_match);
rt::forward!(JsonParser<u16> as FastKeyMatch<u16>: fast_key_match(&self, key_chars: Ptr<u8>, key_length: u32, cursor: Ptr<u16>) -> bool = Self::fast_key_match);
rt::forward!(JsonParser<u8> as FastQuotedKeyMatch<u8>: fast_quoted_key_match(&self, key_chars: Ptr<u8>, key_length: usize, cursor: Ptr<u8>) -> bool = Self::fast_quoted_key_match);
rt::forward!(JsonParser<u16> as FastQuotedKeyMatch<u16>: fast_quoted_key_match(&self, key_chars: Ptr<u8>, key_length: usize, cursor: Ptr<u16>) -> bool = Self::fast_quoted_key_match);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseJsonPropertyValueClosure<Char> {
    pub this_: Ptr<JsonParser<Char>>,
    pub key: Ptr<JsonString>,
}

impl<Char: Copy> ParseJsonPropertyValueClosure<Char> {
    #[inline]
    pub unsafe fn call(&self) -> u32
    where
        JsonParser<Char>: PlaceOf,
    {
        <JsonParser<Char> as PlaceOf>::place_of(&self.this_, self.key)
    }
}

pub trait PlaceOf: Sized {
    unsafe fn place_of(&self, key: Ptr<JsonString>) -> u32;
}

rt::forward!(JsonParser<u8> as ParseFastJsonString<u8>: parse_fast_json_string(&self, cursor: Ptr<LocalCursor<u8>>) -> MaybeHandle<Object> = Self::parse_fast_json_string);
rt::forward!(JsonParser<u16> as ParseFastJsonString<u16>: parse_fast_json_string(&self, cursor: Ptr<LocalCursor<u16>>) -> MaybeHandle<Object> = Self::parse_fast_json_string);

pub trait ParseGeneralJsonNumberAsDoubleOrSmi<Char>: Sized {
    unsafe fn parse_general_json_number_as_double_or_smi(
        &self,
        result_double: Ptr<f64>,
        result_smi: Ptr<i32>,
        start: Ptr<Char>,
    ) -> bool;
}

rt::forward!(JsonParser<u8> as ParseFastJsonPropertyValue<u8>: parse_fast_json_property_value(&self, cursor: Ptr<LocalCursor<u8>>, key: Ptr<JsonString>) -> bool = Self::parse_fast_json_property_value);
rt::forward!(JsonParser<u16> as ParseFastJsonPropertyValue<u16>: parse_fast_json_property_value(&self, cursor: Ptr<LocalCursor<u16>>, key: Ptr<JsonString>) -> bool = Self::parse_fast_json_property_value);

pub unsafe fn get_fast_key_chars(
    isolate: Ptr<Isolate>,
    key: Tagged<String>,
    map: Tagged<Map>,
    no_gc: DisallowGarbageCollection,
) -> Ptr<u8> {
    rt::dcheck!(is_one_byte_string_map(map));
    let roots = ReadOnlyRoots::from_isolate(isolate);
    if map.base.base.eq(roots.internalized_one_byte_string_map().base.base.base) {
        cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(key).get_chars(no_gc)
    } else {
        cast::<ExternalOneByteString, String, _, Tagged<ExternalOneByteString>>(key).get_chars()
    }
}

pub trait ScanJsonPropertyKey<Char>: Sized {
    unsafe fn scan_json_property_key(&self, cont: Ptr<JsonContinuation<Char>>) -> JsonString;
}

pub trait FastKeyMatch<Char>: Sized {
    unsafe fn fast_key_match(&self, key_chars: Ptr<u8>, key_length: u32, cursor: Ptr<Char>) -> bool;
}

pub trait FastQuotedKeyMatch<Char>: Sized {
    unsafe fn fast_quoted_key_match(&self, key_chars: Ptr<u8>, key_length: usize, cursor: Ptr<Char>) -> bool;
}

pub trait ParseFastJsonPropertyValue<Char>: Sized {
    unsafe fn parse_fast_json_property_value(&self, cursor: Ptr<LocalCursor<Char>>, key: Ptr<JsonString>) -> bool;
}

rt::forward!(JsonParser<u8> as PlaceOf: place_of(&self, key: Ptr<JsonString>) -> u32 = Self::place_of);
rt::forward!(JsonParser<u16> as PlaceOf: place_of(&self, key: Ptr<JsonString>) -> u32 = Self::place_of);
rt::forward!(JsonParser<u8> as HashObjectStart: hash_object_start(&self, place: u32) -> u32 = Self::hash_object_start);
rt::forward!(JsonParser<u16> as HashObjectStart: hash_object_start(&self, place: u32) -> u32 = Self::hash_object_start);

pub trait HashObjectStart: Sized {
    unsafe fn hash_object_start(&self, place: u32) -> u32;
}

pub trait ParseJsonNumberAsDoubleOrSmi: Sized {
    unsafe fn parse_json_number_as_double_or_smi(&self, result_double: Ptr<f64>, result_smi: Ptr<i32>) -> bool;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserParseJsonArrayClosure<Char> {
    pub this_: Ptr<JsonParser<Char>>,
}

impl<Char: Copy> JsonParserParseJsonArrayClosure<Char> {
    #[inline]
    pub unsafe fn call(&self, i: u32) -> TaggedSmi { Smi::from_int(*self.this_.smi_elements.index_mut(i as usize)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParserParseJsonArrayClosure_2<Char> {
    pub place: u32,
    pub _of: PhantomData<Char>,
}

impl<Char: Copy> JsonParserParseJsonArrayClosure_2<Char> {
    #[inline]
    pub unsafe fn call(&self) -> u32 { self.place }
}

pub trait Type: Sized {
    unsafe fn type_(&self) -> JsonContinuationType;
}

rt::forward!(JsonParser<u8> as ParseJsonNumberAsDoubleOrSmi: parse_json_number_as_double_or_smi(&self, result_double: Ptr<f64>, result_smi: Ptr<i32>) -> bool = Self::parse_json_number_as_double_or_smi);
rt::forward!(JsonParser<u16> as ParseJsonNumberAsDoubleOrSmi: parse_json_number_as_double_or_smi(&self, result_double: Ptr<f64>, result_smi: Ptr<i32>) -> bool = Self::parse_json_number_as_double_or_smi);
rt::forward!(JsonParser<u8> as ParseGeneralJsonNumberAsDoubleOrSmi<u8>: parse_general_json_number_as_double_or_smi(&self, result_double: Ptr<f64>, result_smi: Ptr<i32>, start: Ptr<u8>) -> bool = Self::parse_general_json_number_as_double_or_smi);
rt::forward!(JsonParser<u16> as ParseGeneralJsonNumberAsDoubleOrSmi<u16>: parse_general_json_number_as_double_or_smi(&self, result_double: Ptr<f64>, result_smi: Ptr<i32>, start: Ptr<u16>) -> bool = Self::parse_general_json_number_as_double_or_smi);

// DCHECK(!string.is_null());
pub unsafe fn matches_<Char: Copy>(chars: Vector<Char>, string: DirectHandle<String>) -> bool
where
    Ptr<u8>: CompareCharsEqual<Char>,
    Ptr<u16>: CompareCharsEqual<Char>,
{
    string.is_equal_to::<{ EqualityType::WholeString as i32 }, _>(chars)
}

pub trait DecodeString: Sized {
    unsafe fn decode_string(&self, sink: Ptr<u8>, start: u32, length: u32);
}

pub trait DecodeStringU16: Sized {
    unsafe fn decode_string(&self, sink: Ptr<u16>, start: u32, length: u32);
}

rt::forward!(JsonParser<u8> as MakeString: make_string(&self, string: Ptr<JsonString>, hint: Handle_2<String>) -> Handle_2<String> = Self::make_string);
rt::forward!(JsonParser<u16> as MakeString: make_string(&self, string: Ptr<JsonString>, hint: Handle_2<String>) -> Handle_2<String> = Self::make_string);

/// Copies characters until {length} or the first backslash, and returns how
/// many. Both sides have to have space for {length} characters.
#[inline(always)]
pub unsafe fn copy_until_backslash_u8(source: Ptr<u8>, sink: Ptr<u8>, length: u32) -> u32 {
    let tag = rt::room!(Simd<u8, 16>);
    let stride: u32 = 16;
    let backslash = set_u8(tag, 92);
    let mut i: u32 = 0;
    while length.wrapping_sub(i) >= stride {
        'next: {
            let input = load_u(tag, source.offset(i as isize));
            store_u(input, tag, sink.offset(i as isize));
            let found = eq(input, backslash);
            if all_false(tag, found) {
                break 'next;
            }
            return i.wrapping_add(find_known_first_true(tag, found) as u32);
        }
        i = i.wrapping_add(stride);
    }
    while i < length && *source.offset(i as isize) != 92 {
        *sink.offset(i as isize).m() = *source.offset(i as isize);
        i += 1;
    }
    i
}

#[inline(always)]
pub unsafe fn copy_until_backslash<Char: Copy, SinkChar: Copy>(
    source: Ptr<Char>,
    sink: Ptr<SinkChar>,
    length: u32,
) -> u32
where
    Ptr<Char>: Find<i8>,
    __copy_impl: CallWithFirst<Ptr<Char>, SinkChar, Ptr<SinkChar>>,
{
    let backslash = find_2::<i8, _>(source, source.offset(length as isize), Ptr::to(&mut 92));
    copy_ptr(source, backslash, sink);
    rt::ptr_diff(backslash, source) as u32
}

#[inline(always)]
pub unsafe fn copy_until_backslash_u16(source: Ptr<u16>, sink: Ptr<u16>, length: u32) -> u32 {
    let tag = rt::room!(Simd<u16, 8>);
    let stride: u32 = 8;
    let backslash = set_u16(tag, 92);
    let mut i: u32 = 0;
    while length.wrapping_sub(i) >= stride {
        'next: {
            let input = load_u(tag, source.offset(i as isize));
            store_u(input, tag, sink.offset(i as isize));
            let found = eq(input, backslash);
            if all_false(tag, found) {
                break 'next;
            }
            return i.wrapping_add(find_known_first_true(tag, found) as u32);
        }
        i = i.wrapping_add(stride);
    }
    while i < length && *source.offset(i as isize) != 92 {
        *sink.offset(i as isize).m() = *source.offset(i as isize);
        i += 1;
    }
    i
}

rt::forward!(JsonParser<u8> as DecodeString: decode_string(&self, sink: Ptr<u8>, start: u32, length: u32) = Self::decode_string_ptr_u8);
rt::forward!(JsonParser<u8> as DecodeStringU16: decode_string(&self, sink: Ptr<u16>, start: u32, length: u32) = Self::decode_string_ptr_u16);
rt::forward!(JsonParser<u16> as DecodeString: decode_string(&self, sink: Ptr<u8>, start: u32, length: u32) = Self::decode_string_ptr_u8);
rt::forward!(JsonParser<u16> as DecodeStringU16: decode_string(&self, sink: Ptr<u16>, start: u32, length: u32) = Self::decode_string_ptr_u16);
rt::forward!(JsonParser<u8> as ScanJsonString: scan_json_string(&self, needs_internalization: bool, scanned: u32) -> JsonString = Self::scan_json_string);
rt::forward!(JsonParser<u16> as ScanJsonString: scan_json_string(&self, needs_internalization: bool, scanned: u32) -> JsonString = Self::scan_json_string);

pub trait Construct: Sized {
    unsafe fn construct(&self, isolate: Ptr<Isolate>, source: Handle_2<String>, script_details: OptionalScriptDetails);
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/json/json_parser.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
